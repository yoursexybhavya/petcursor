use crate::controller::{PetState, SwatSide};
use crate::math::{clamp, TAU};
use crate::pose::{AnimalKind, CoatId};
use std::sync::{Arc, Mutex};

const SAMPLE_RATE: f32 = 44_100.0;

#[cfg(target_os = "macos")]
mod platform_audio {
    use super::DspState;
    use super::SAMPLE_RATE;
    use std::ffi::c_void;
    use std::ptr::null_mut;
    use std::sync::{Arc, Mutex};

    const K_AUDIO_UNIT_TYPE_OUTPUT: u32 = u32::from_be_bytes(*b"auou");
    const K_AUDIO_UNIT_SUBTYPE_DEFAULT_OUTPUT: u32 = u32::from_be_bytes(*b"def ");
    const K_AUDIO_UNIT_MANUFACTURER_APPLE: u32 = u32::from_be_bytes(*b"appl");
    const K_AUDIO_FORMAT_LINEAR_PCM: u32 = u32::from_be_bytes(*b"lpcm");
    const K_AUDIO_FORMAT_FLAG_IS_FLOAT: u32 = 1 << 0;
    const K_AUDIO_FORMAT_FLAG_IS_PACKED: u32 = 1 << 3;
    const K_AUDIO_FORMAT_FLAG_IS_NON_INTERLEAVED: u32 = 1 << 5;
    const K_AUDIO_UNIT_PROP_STREAM_FORMAT: u32 = 8;
    const K_AUDIO_UNIT_PROP_SET_RENDER_CALLBACK: u32 = 23;
    const K_AUDIO_UNIT_SCOPE_INPUT: u32 = 1;

    #[repr(C)]
    struct AudioComponentDescription {
        component_type: u32,
        component_sub_type: u32,
        component_manufacturer: u32,
        component_flags: u32,
        component_flags_mask: u32,
    }

    #[repr(C)]
    struct AudioStreamBasicDescription {
        sample_rate: f64,
        format_id: u32,
        format_flags: u32,
        bytes_per_packet: u32,
        frames_per_packet: u32,
        bytes_per_frame: u32,
        channels_per_frame: u32,
        bits_per_channel: u32,
        reserved: u32,
    }

    #[repr(C)]
    struct AudioBuffer {
        number_channels: u32,
        data_byte_size: u32,
        data: *mut c_void,
    }

    #[repr(C)]
    struct AudioBufferList {
        number_buffers: u32,
        buffers: [AudioBuffer; 2],
    }

    type RenderCallbackFn = unsafe extern "C" fn(
        in_ref_con: *mut c_void,
        io_action_flags: *mut u32,
        in_time_stamp: *const c_void,
        in_bus_number: u32,
        in_number_frames: u32,
        io_data: *mut AudioBufferList,
    ) -> i32;

    #[repr(C)]
    struct AURenderCallbackStruct {
        input_proc: RenderCallbackFn,
        input_proc_ref_con: *mut c_void,
    }

    extern "C" {
        fn AudioComponentFindNext(comp: *mut c_void, desc: *const AudioComponentDescription) -> *mut c_void;
        fn AudioComponentInstanceNew(comp: *mut c_void, out: *mut *mut c_void) -> i32;
        fn AudioComponentInstanceDispose(unit: *mut c_void) -> i32;
        fn AudioUnitSetProperty(
            unit: *mut c_void,
            id: u32,
            scope: u32,
            element: u32,
            data: *const c_void,
            size: u32,
        ) -> i32;
        fn AudioUnitInitialize(unit: *mut c_void) -> i32;
        fn AudioUnitUninitialize(unit: *mut c_void) -> i32;
        fn AudioOutputUnitStart(unit: *mut c_void) -> i32;
        fn AudioOutputUnitStop(unit: *mut c_void) -> i32;
    }

    unsafe extern "C" fn audio_render_cb(
        in_ref_con: *mut c_void,
        _io_action_flags: *mut u32,
        _in_time_stamp: *const c_void,
        _in_bus_number: u32,
        in_number_frames: u32,
        io_data: *mut AudioBufferList,
    ) -> i32 {
        if in_ref_con.is_null() || io_data.is_null() {
            return 0;
        }
        let arc = &*(in_ref_con as *const Mutex<DspState>);
        let abl = &mut *io_data;
        let n = in_number_frames as usize;
        let mut bufs: [*mut f32; 2] = [null_mut(), null_mut()];
        for ch in 0..(abl.number_buffers as usize).min(2) {
            bufs[ch] = abl.buffers[ch].data as *mut f32;
        }
        if bufs[0].is_null() || bufs[1].is_null() {
            return 0;
        }
        let l = std::slice::from_raw_parts_mut(bufs[0], n);
        let r = std::slice::from_raw_parts_mut(bufs[1], n);
        if let Ok(mut st) = arc.try_lock() {
            st.render(l, r);
        } else {
            l.fill(0.0);
            r.fill(0.0);
        }
        0
    }

    pub struct Sink {
        dsp: Arc<Mutex<DspState>>,
        unit: *mut c_void,
        running: bool,
    }

    impl Sink {
        pub fn new(dsp: Arc<Mutex<DspState>>) -> Self {
            Self { dsp, unit: null_mut(), running: false }
        }

        pub fn ensure_running(&mut self) {
            if self.unit.is_null() {
                unsafe {
                    let desc = AudioComponentDescription {
                        component_type: K_AUDIO_UNIT_TYPE_OUTPUT,
                        component_sub_type: K_AUDIO_UNIT_SUBTYPE_DEFAULT_OUTPUT,
                        component_manufacturer: K_AUDIO_UNIT_MANUFACTURER_APPLE,
                        component_flags: 0,
                        component_flags_mask: 0,
                    };
                    let comp = AudioComponentFindNext(null_mut(), &desc);
                    if comp.is_null() {
                        return;
                    }
                    let mut unit: *mut c_void = null_mut();
                    if AudioComponentInstanceNew(comp, &mut unit) != 0 || unit.is_null() {
                        return;
                    }
                    let asbd = AudioStreamBasicDescription {
                        sample_rate: SAMPLE_RATE as f64,
                        format_id: K_AUDIO_FORMAT_LINEAR_PCM,
                        format_flags: K_AUDIO_FORMAT_FLAG_IS_FLOAT
                            | K_AUDIO_FORMAT_FLAG_IS_PACKED
                            | K_AUDIO_FORMAT_FLAG_IS_NON_INTERLEAVED,
                        bytes_per_packet: 4,
                        frames_per_packet: 1,
                        bytes_per_frame: 4,
                        channels_per_frame: 2,
                        bits_per_channel: 32,
                        reserved: 0,
                    };
                    AudioUnitSetProperty(
                        unit,
                        K_AUDIO_UNIT_PROP_STREAM_FORMAT,
                        K_AUDIO_UNIT_SCOPE_INPUT,
                        0,
                        &asbd as *const _ as *const c_void,
                        std::mem::size_of::<AudioStreamBasicDescription>() as u32,
                    );
                    let raw_ptr = Arc::as_ptr(&self.dsp) as *mut c_void;
                    let cb = AURenderCallbackStruct {
                        input_proc: audio_render_cb,
                        input_proc_ref_con: raw_ptr,
                    };
                    AudioUnitSetProperty(
                        unit,
                        K_AUDIO_UNIT_PROP_SET_RENDER_CALLBACK,
                        K_AUDIO_UNIT_SCOPE_INPUT,
                        0,
                        &cb as *const _ as *const c_void,
                        std::mem::size_of::<AURenderCallbackStruct>() as u32,
                    );
                    if AudioUnitInitialize(unit) != 0 {
                        AudioComponentInstanceDispose(unit);
                        return;
                    }
                    self.unit = unit;
                }
            }
            if !self.running && !self.unit.is_null() {
                unsafe {
                    if AudioOutputUnitStart(self.unit) == 0 {
                        self.running = true;
                    }
                }
            }
        }

        pub fn stop(&mut self) {
            if self.running && !self.unit.is_null() {
                unsafe {
                    AudioOutputUnitStop(self.unit);
                }
                self.running = false;
            }
        }
    }

    impl Drop for Sink {
        fn drop(&mut self) {
            self.stop();
            if !self.unit.is_null() {
                unsafe {
                    AudioUnitUninitialize(self.unit);
                    AudioComponentInstanceDispose(self.unit);
                }
                self.unit = null_mut();
            }
        }
    }
}

#[cfg(target_os = "windows")]
mod platform_audio {
    use super::DspState;
    use super::SAMPLE_RATE;
    use std::ffi::c_void;
    use std::ptr::null_mut;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex};
    use std::thread::JoinHandle;

    #[repr(C)]
    struct WaveFormatEx {
        w_format_tag: u16,
        n_channels: u16,
        n_samples_per_sec: u32,
        n_avg_bytes_per_sec: u32,
        n_block_align: u16,
        w_bits_per_sample: u16,
        cb_size: u16,
    }

    #[repr(C)]
    struct WaveHdr {
        lp_data: *mut i16,
        dw_buffer_length: u32,
        dw_bytes_recorded: u32,
        dw_user: usize,
        dw_flags: u32,
        dw_loops: u32,
        lp_next: *mut c_void,
        reserved: usize,
    }

    extern "system" {
        fn waveOutOpen(phwo: *mut *mut c_void, u_device_id: u32, pwfx: *const WaveFormatEx, dw_callback: usize, dw_instance: usize, fdw_open: u32) -> u32;
        fn waveOutClose(hwo: *mut c_void) -> u32;
        fn waveOutPrepareHeader(hwo: *mut c_void, pwh: *mut WaveHdr, cbwh: u32) -> u32;
        fn waveOutUnprepareHeader(hwo: *mut c_void, pwh: *mut WaveHdr, cbwh: u32) -> u32;
        fn waveOutWrite(hwo: *mut c_void, pwh: *mut WaveHdr, cbwh: u32) -> u32;
        fn waveOutReset(hwo: *mut c_void) -> u32;
    }

    pub struct Sink {
        dsp: Arc<Mutex<DspState>>,
        active: Arc<AtomicBool>,
        worker: Option<JoinHandle<()>>,
    }

    impl Sink {
        pub fn new(dsp: Arc<Mutex<DspState>>) -> Self {
            Self { dsp, active: Arc::new(AtomicBool::new(false)), worker: None }
        }

        pub fn ensure_running(&mut self) {
            if self.active.load(Ordering::Relaxed) {
                return;
            }
            self.stop();
            let flag = Arc::new(AtomicBool::new(true));
            self.active = flag.clone();
            let dsp = self.dsp.clone();
            self.worker = std::thread::Builder::new()
                .name("pet-audio".into())
                .spawn(move || unsafe {
                    let wfx = WaveFormatEx {
                        w_format_tag: 1, // WAVE_FORMAT_PCM
                        n_channels: 2,
                        n_samples_per_sec: SAMPLE_RATE as u32,
                        n_avg_bytes_per_sec: SAMPLE_RATE as u32 * 4,
                        n_block_align: 4,
                        w_bits_per_sample: 16,
                        cb_size: 0,
                    };
                    let mut hwo: *mut c_void = null_mut();
                    if waveOutOpen(&mut hwo, 0xFFFF_FFFFu32, &wfx, 0, 0, 0) != 0 || hwo.is_null() {
                        flag.store(false, Ordering::Relaxed);
                        return;
                    }
                    const N_FRAMES: usize = 1024;
                    const N_BUFS: usize = 3;
                    let mut pcm = vec![vec![0i16; N_FRAMES * 2]; N_BUFS];
                    let mut hdrs = [
                        WaveHdr { lp_data: null_mut(), dw_buffer_length: (N_FRAMES * 4) as u32, dw_bytes_recorded: 0, dw_user: 0, dw_flags: 1, dw_loops: 0, lp_next: null_mut(), reserved: 0 },
                        WaveHdr { lp_data: null_mut(), dw_buffer_length: (N_FRAMES * 4) as u32, dw_bytes_recorded: 0, dw_user: 0, dw_flags: 1, dw_loops: 0, lp_next: null_mut(), reserved: 0 },
                        WaveHdr { lp_data: null_mut(), dw_buffer_length: (N_FRAMES * 4) as u32, dw_bytes_recorded: 0, dw_user: 0, dw_flags: 1, dw_loops: 0, lp_next: null_mut(), reserved: 0 },
                    ];
                    let mut fl = [0.0f32; N_FRAMES];
                    let mut fr = [0.0f32; N_FRAMES];
                    for (i, h) in hdrs.iter_mut().enumerate() {
                        h.lp_data = pcm[i].as_mut_ptr();
                        let _ = waveOutPrepareHeader(hwo, h, std::mem::size_of::<WaveHdr>() as u32);
                    }
                    while flag.load(Ordering::Relaxed) {
                        let mut wrote = false;
                        for (i, h) in hdrs.iter_mut().enumerate() {
                            if (h.dw_flags & 1) != 0 {
                                if let Ok(mut st) = dsp.lock() {
                                    st.render(&mut fl, &mut fr);
                                } else {
                                    fl.fill(0.0);
                                    fr.fill(0.0);
                                }
                                for f in 0..N_FRAMES {
                                    pcm[i][f * 2] = (fl[f] * 32767.0).clamp(-32767.0, 32767.0) as i16;
                                    pcm[i][f * 2 + 1] = (fr[f] * 32767.0).clamp(-32767.0, 32767.0) as i16;
                                }
                                let _ = waveOutWrite(hwo, h, std::mem::size_of::<WaveHdr>() as u32);
                                wrote = true;
                            }
                        }
                        if !wrote {
                            std::thread::sleep(std::time::Duration::from_millis(8));
                        }
                    }
                    let _ = waveOutReset(hwo);
                    for h in &mut hdrs {
                        let _ = waveOutUnprepareHeader(hwo, h, std::mem::size_of::<WaveHdr>() as u32);
                    }
                    let _ = waveOutClose(hwo);
                })
                .ok();
        }

        pub fn stop(&mut self) {
            self.active.store(false, Ordering::Relaxed);
            if let Some(h) = self.worker.take() {
                let _ = h.join();
            }
        }
    }

    impl Drop for Sink {
        fn drop(&mut self) {
            self.stop();
        }
    }
}

#[cfg(target_os = "linux")]
mod platform_audio {
    use super::DspState;
    use super::SAMPLE_RATE;
    use std::io::Write;
    use std::process::{Command, Stdio};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex};
    use std::thread::JoinHandle;

    pub struct Sink {
        dsp: Arc<Mutex<DspState>>,
        active: Arc<AtomicBool>,
        worker: Option<JoinHandle<()>>,
    }

    impl Sink {
        pub fn new(dsp: Arc<Mutex<DspState>>) -> Self {
            Self { dsp, active: Arc::new(AtomicBool::new(false)), worker: None }
        }

        pub fn ensure_running(&mut self) {
            if self.active.load(Ordering::Relaxed) {
                return;
            }
            self.stop();
            let flag = Arc::new(AtomicBool::new(true));
            self.active = flag.clone();
            let dsp = self.dsp.clone();
            let rate = format!("{}", SAMPLE_RATE as u32);
            self.worker = std::thread::Builder::new()
                .name("pet-audio".into())
                .spawn(move || {
                    let candidates: &[(&str, &[&str])] = &[
                        ("pw-cat", &["--playback", "--raw", "--rate", &rate, "--channels", "2", "--format", "s16", "-"]),
                        ("paplay", &["--raw", "--rate=44100", "--format=s16le", "--channels=2"]),
                        ("aplay", &["-q", "-f", "S16_LE", "-r", "44100", "-c", "2", "-t", "raw", "-"]),
                    ];
                    let mut child = None;
                    for (bin, args) in candidates {
                        if let Ok(c) = Command::new(bin)
                            .args(*args)
                            .stdin(Stdio::piped())
                            .stdout(Stdio::null())
                            .stderr(Stdio::null())
                            .spawn()
                        {
                            child = Some(c);
                            break;
                        }
                    }
                    let Some(mut ch) = child else {
                        flag.store(false, Ordering::Relaxed);
                        return;
                    };
                    let Some(mut stdin) = ch.stdin.take() else {
                        let _ = ch.kill();
                        let _ = ch.wait();
                        flag.store(false, Ordering::Relaxed);
                        return;
                    };
                    const N_FRAMES: usize = 1024;
                    let mut fl = [0.0f32; N_FRAMES];
                    let mut fr = [0.0f32; N_FRAMES];
                    let mut bytes = vec![0u8; N_FRAMES * 4];
                    while flag.load(Ordering::Relaxed) {
                        if let Ok(mut st) = dsp.lock() {
                            st.render(&mut fl, &mut fr);
                        } else {
                            fl.fill(0.0);
                            fr.fill(0.0);
                        }
                        for i in 0..N_FRAMES {
                            let l = (fl[i] * 32767.0).clamp(-32767.0, 32767.0) as i16;
                            let r = (fr[i] * 32767.0).clamp(-32767.0, 32767.0) as i16;
                            let le = l.to_le_bytes();
                            let re = r.to_le_bytes();
                            bytes[i * 4] = le[0];
                            bytes[i * 4 + 1] = le[1];
                            bytes[i * 4 + 2] = re[0];
                            bytes[i * 4 + 3] = re[1];
                        }
                        if stdin.write_all(&bytes).is_err() {
                            break;
                        }
                    }
                    drop(stdin);
                    let _ = ch.kill();
                    let _ = ch.wait();
                    flag.store(false, Ordering::Relaxed);
                })
                .ok();
        }

        pub fn stop(&mut self) {
            self.active.store(false, Ordering::Relaxed);
            if let Some(h) = self.worker.take() {
                let _ = h.join();
            }
        }
    }

    impl Drop for Sink {
        fn drop(&mut self) {
            self.stop();
        }
    }
}

#[derive(Copy, Clone, Debug)]
enum VoiceKind {
    CatMeow { pitch: f32, soft: bool },
    DogBark { pitch: f32, soft: bool },
    HamsterSqueak { pitch: f32, soft: bool },
    RabbitThump { pitch: f32, soft: bool },
    PawPat { double: bool },
    FallWhoosh,
    StretchRub { drop: bool },
}

#[derive(Copy, Clone, Debug)]
struct Voice {
    active: bool,
    kind: VoiceKind,
    t: f32,
    dur: f32,
    gain: f32,
    phase: f32,
    phase2: f32,
    lp1: f32,
    lp2: f32,
    bp1: f32,
}

impl Default for Voice {
    fn default() -> Self {
        Self {
            active: false,
            kind: VoiceKind::PawPat { double: false },
            t: 0.0,
            dur: 0.1,
            gain: 1.0,
            phase: 0.0,
            phase2: 0.0,
            lp1: 0.0,
            lp2: 0.0,
            bp1: 0.0,
        }
    }
}

struct LoopEnv {
    env: f32,
    target: f32,
    rate: f32,
    phase: f32,
    phase2: f32,
    lp: f32,
    bp: f32,
}

impl Default for LoopEnv {
    fn default() -> Self {
        Self {
            env: 0.0,
            target: 0.0,
            rate: 1.0,
            phase: 0.0,
            phase2: 0.0,
            lp: 0.0,
            bp: 0.0,
        }
    }
}

struct DelayedTrigger {
    delay_s: f32,
    kind: VoiceKind,
    gain: f32,
}

struct DspState {
    voices: [Voice; 8],
    loops: [LoopEnv; 3], // 0: Happy, 1: Roll, 2: Sleep
    delayed: Option<DelayedTrigger>,
    rng: u32,
    master_gain: f32,
    muted: bool,
    silent_samples: u32,
    kind: AnimalKind,
}

impl DspState {
    fn new() -> Self {
        Self {
            voices: [Voice::default(); 8],
            loops: [LoopEnv::default(), LoopEnv::default(), LoopEnv::default()],
            delayed: None,
            rng: 0x1234_5678,
            master_gain: 0.5,
            muted: false,
            silent_samples: 0,
            kind: AnimalKind::Cat,
        }
    }

    #[inline]
    fn white_noise(&mut self) -> f32 {
        // Fast xorshift32
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        (x as i32 as f32) * (1.0 / 2_147_483_648.0)
    }

    fn spawn(&mut self, kind: VoiceKind, dur: f32, gain: f32) {
        if let Some(slot) = self.voices.iter_mut().find(|v| !v.active) {
            *slot = Voice {
                active: true,
                kind,
                t: 0.0,
                dur,
                gain,
                phase: 0.0,
                phase2: 0.0,
                lp1: 0.0,
                lp2: 0.0,
                bp1: 0.0,
            };
        }
        self.silent_samples = 0;
    }

    fn render(&mut self, out_l: &mut [f32], out_r: &mut [f32]) {
        let dt = 1.0 / SAMPLE_RATE;
        if let Some(mut d) = self.delayed.take() {
            d.delay_s -= out_l.len() as f32 * dt;
            if d.delay_s <= 0.0 {
                self.spawn(d.kind, 0.28, d.gain);
            } else {
                self.delayed = Some(d);
            }
        }

        let gain = if self.muted { 0.0 } else { self.master_gain };
        let mut any_sound = false;

        for i in 0..out_l.len() {
            let noise = self.white_noise();
            let mut sum = 0.0f32;

            // Active one-shot voices
            for v in &mut self.voices {
                if !v.active {
                    continue;
                }
                v.t += dt;
                if v.t >= v.dur {
                    v.active = false;
                    continue;
                }
                any_sound = true;
                let u = v.t / v.dur;
                let sample = match v.kind {
                    VoiceKind::CatMeow { pitch, soft } => {
                        let env = if soft {
                            (u * std::f32::consts::PI).sin().powf(0.8)
                        } else {
                            (u / 0.14).min(1.0) * (1.0 - ((u - 0.14).max(0.0) / 0.86)).powf(1.2)
                        };
                        let f0 = if soft {
                            mix_f(520.0, 620.0, (u * std::f32::consts::PI).sin()) * pitch
                        } else {
                            let rise = (u / 0.22).min(1.0);
                            let fall = ((u - 0.22).max(0.0) / 0.78).min(1.0);
                            mix_f(410.0, 690.0, rise) * mix_f(1.0, 0.56, fall * fall) * pitch
                        };
                        v.phase = (v.phase + f0 * dt).fract();
                        // Warm saw+sine blend shaped by 2 soft lowpass formants
                        let osc = (v.phase * TAU).sin() * 0.6 + (v.phase * 2.0 - 1.0) * 0.32 + noise * 0.08;
                        let fc = (950.0 + 700.0 * (u * std::f32::consts::PI).sin()) * pitch;
                        let a1 = (TAU * fc * dt).min(0.85);
                        v.lp1 += (osc - v.lp1) * a1;
                        v.lp2 += (v.lp1 - v.lp2) * (a1 * 0.75);
                        v.lp2 * env * 0.34
                    }
                    VoiceKind::DogBark { pitch, soft } => {
                        let env = (u / 0.08).min(1.0) * (1.0 - u).powf(if soft { 2.2 } else { 1.6 });
                        let f0 = if soft {
                            mix_f(230.0, 120.0, u) * pitch
                        } else {
                            mix_f(460.0, 190.0, u.powf(0.6)) * pitch
                        };
                        v.phase = (v.phase + f0 * dt).fract();
                        let raw = (v.phase * TAU).sin() * 0.55 + (v.phase * 2.0 - 1.0) * 0.25 + noise * 0.35;
                        let a = (TAU * (if soft { 520.0 } else { 1150.0 }) * dt).min(0.8);
                        v.lp1 += (raw - v.lp1) * a;
                        v.lp1 * env * if soft { 0.28 } else { 0.42 }
                    }
                    VoiceKind::HamsterSqueak { pitch, soft } => {
                        let env = (u * std::f32::consts::PI).sin().powf(0.6);
                        let f0 = mix_f(if soft { 1900.0 } else { 2500.0 }, if soft { 2400.0 } else { 3300.0 }, (u * std::f32::consts::PI).sin()) * pitch;
                        v.phase = (v.phase + f0 * dt).fract();
                        let osc = (v.phase * TAU).sin() * 0.85 + noise * 0.05;
                        osc * env * if soft { 0.14 } else { 0.20 }
                    }
                    VoiceKind::RabbitThump { pitch, soft } => {
                        let env = (1.0 - u).powf(2.4);
                        let f0 = mix_f(145.0, 52.0, u.powf(0.4)) * pitch;
                        v.phase = (v.phase + f0 * dt).fract();
                        let a = (TAU * 380.0 * dt).min(0.8);
                        v.lp1 += (noise - v.lp1) * a;
                        ((v.phase * TAU).sin() * 0.75 + v.lp1 * 0.65) * env * if soft { 0.22 } else { 0.45 }
                    }
                    VoiceKind::PawPat { double } => {
                        let env = (1.0 - u).powf(3.0);
                        let f0 = mix_f(190.0, 75.0, u);
                        v.phase = (v.phase + f0 * dt).fract();
                        let a = (TAU * 900.0 * dt).min(0.8);
                        v.lp1 += (noise - v.lp1) * a;
                        let tap2 = if double && u > 0.35 && u < 0.7 { 0.65 } else { 0.0 };
                        ((v.phase * TAU).sin() * 0.3 + v.lp1 * 0.8) * (env + tap2 * 0.5) * 0.22
                    }
                    VoiceKind::FallWhoosh => {
                        let whoosh = (u * std::f32::consts::PI).sin();
                        let fc = mix_f(320.0, 950.0, (u * std::f32::consts::PI).sin());
                        let a = (TAU * fc * dt).min(0.8);
                        v.lp1 += (noise - v.lp1) * a;
                        v.bp1 += (v.lp1 - v.bp1) * (a * 0.5);
                        let thump_u = ((u - 0.55) / 0.14).clamp(0.0, 1.0);
                        let thump = if u > 0.55 && u < 0.7 {
                            (1.0 - thump_u).powi(2) * (v.phase2 * TAU).sin() * 0.4
                        } else {
                            0.0
                        };
                        v.phase2 = (v.phase2 + 95.0 * dt).fract();
                        (v.lp1 - v.bp1) * whoosh * 0.28 + thump
                    }
                    VoiceKind::StretchRub { drop } => {
                        let env = (u * std::f32::consts::PI).sin();
                        let a = (TAU * if drop { 720.0 } else { 1400.0 } * dt).min(0.8);
                        v.lp1 += (noise - v.lp1) * a;
                        v.bp1 += (v.lp1 - v.bp1) * (a * 0.4);
                        let pop = if drop { (v.phase * TAU).sin() * (1.0 - u).powi(2) * 0.2 } else { 0.0 };
                        v.phase = (v.phase + 280.0 * dt).fract();
                        ((v.lp1 - v.bp1) * 0.16 * env) + pop
                    }
                };
                sum += sample * v.gain;
            }

            // Continuous loops (0: Happy/Purr, 1: Roll, 2: Sleep)
            for (li, lp) in self.loops.iter_mut().enumerate() {
                let speed = if lp.target > lp.env { 4.0 } else { 2.5 };
                lp.env += (lp.target - lp.env) * (dt * speed).min(1.0);
                if lp.env < 1e-4 {
                    lp.env = 0.0;
                    continue;
                }
                any_sound = true;
                let s = match li {
                    0 => match self.kind {
                        AnimalKind::Cat => {
                            lp.phase = (lp.phase + 26.0 * lp.rate * dt).fract();
                            lp.phase2 = (lp.phase2 + 52.0 * lp.rate * dt).fract();
                            let mod26 = 0.55 + 0.45 * (lp.phase * TAU).sin();
                            let a = (TAU * 220.0 * dt).min(0.5);
                            lp.lp += (noise - lp.lp) * a;
                            (lp.lp * 0.65 + (lp.phase2 * TAU).sin() * 0.12) * mod26 * 0.28
                        }
                        AnimalKind::Dog | AnimalKind::Pug | AnimalKind::Dachshund => {
                            lp.phase = (lp.phase + 4.2 * dt).fract();
                            let breath = (lp.phase * TAU).sin().abs().powf(1.5);
                            let a = (TAU * 1300.0 * dt).min(0.7);
                            lp.lp += (noise - lp.lp) * a;
                            lp.bp += (lp.lp - lp.bp) * (a * 0.3);
                            (lp.lp - lp.bp) * breath * 0.14
                        }
                        _ => {
                            lp.phase = (lp.phase + 7.5 * dt).fract();
                            let tick = ((lp.phase * TAU).sin() > 0.7) as i32 as f32;
                            let a = (TAU * 1800.0 * dt).min(0.7);
                            lp.lp += (noise - lp.lp) * a;
                            lp.lp * tick * 0.10
                        }
                    },
                    1 => {
                        let a = (TAU * 680.0 * dt).min(0.6);
                        lp.lp += (noise - lp.lp) * a;
                        lp.bp += (lp.lp - lp.bp) * (a * 0.4);
                        (lp.lp - lp.bp) * 0.16
                    }
                    _ => {
                        lp.phase = (lp.phase + 0.28 * dt).fract();
                        let breath = 0.25 + 0.75 * (0.5 - 0.5 * (lp.phase * TAU).cos());
                        let a = (TAU * 420.0 * dt).min(0.5);
                        lp.lp += (noise - lp.lp) * a;
                        lp.lp * breath * 0.09
                    }
                };
                sum += s * lp.env;
            }

            let out = clamp(sum * gain, -0.95, 0.95);
            out_l[i] = out;
            out_r[i] = out;
        }

        if any_sound && gain > 0.001 {
            self.silent_samples = 0;
        } else {
            self.silent_samples = self.silent_samples.saturating_add(out_l.len() as u32);
        }
    }
}

#[inline]
fn mix_f(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

pub struct AudioEngine {
    dsp: Arc<Mutex<DspState>>,
    sink: platform_audio::Sink,
    coat: CoatId,
    sleep_started_ms: f64,
    last_meow_ms: f64,
    last_paw_at: Option<std::time::Instant>,
    rng: u32,
}

impl AudioEngine {
    pub fn new(coat: CoatId, enabled: bool, volume: f32) -> Self {
        let dsp = Arc::new(Mutex::new(DspState::new()));
        if let Ok(mut st) = dsp.lock() {
            st.muted = !enabled;
            st.master_gain = clamp(volume, 0.0, 1.0);
            st.kind = coat.animal();
        }
        let sink = platform_audio::Sink::new(dsp.clone());
        Self {
            dsp,
            sink,
            coat,
            sleep_started_ms: -1e9,
            last_meow_ms: -1e9,
            last_paw_at: None,
            rng: 0x9E37_79B9,
        }
    }

    fn jitter(&mut self, vary: f32) -> f32 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        let u = (x & 0xFFFF) as f32 / 65535.0;
        1.0 + (u - 0.5) * vary
    }

    fn ensure_running(&mut self) {
        if let Ok(st) = self.dsp.lock() {
            if st.muted {
                return;
            }
        }
        self.sink.ensure_running();
    }

    fn stop_unit(&mut self) {
        self.sink.stop();
    }

    pub fn set_coat(&mut self, coat: CoatId) {
        self.coat = coat;
        if let Ok(mut st) = self.dsp.lock() {
            st.kind = coat.animal();
        }
    }

    pub fn set_enabled(&mut self, on: bool) {
        if let Ok(mut st) = self.dsp.lock() {
            st.muted = !on;
            if !on {
                for l in &mut st.loops {
                    l.target = 0.0;
                    l.env = 0.0;
                }
                for v in &mut st.voices {
                    v.active = false;
                }
            }
        }
        if !on {
            self.stop_unit();
        }
    }

    pub fn set_volume(&mut self, vol: f32) {
        if let Ok(mut st) = self.dsp.lock() {
            st.master_gain = clamp(vol, 0.0, 1.0);
        }
    }

    pub fn play_meow(&mut self, loud: f32, now_ms: f64) {
        let gap_ms = if loud > 0.5 { 700.0 } else { 350.0 };
        if now_ms - self.last_meow_ms < gap_ms {
            return;
        }
        self.last_meow_ms = now_ms;
        let pitch = self.coat.pitch_rate() * self.jitter(0.1);
        let soft = loud <= 0.5;
        let (kind, dur, repeat) = match self.coat.animal() {
            AnimalKind::Cat => (VoiceKind::CatMeow { pitch, soft }, if soft { 0.24 } else { 0.42 }, None),
            AnimalKind::Dog | AnimalKind::Pug | AnimalKind::Dachshund => (
                VoiceKind::DogBark { pitch, soft },
                if soft { 0.18 } else { 0.24 },
                if !soft { Some(0.36) } else { None },
            ),
            AnimalKind::Hamster => (
                VoiceKind::HamsterSqueak { pitch, soft },
                if soft { 0.12 } else { 0.18 },
                if !soft { Some(0.30) } else { None },
            ),
            AnimalKind::Rabbit => (
                VoiceKind::RabbitThump { pitch, soft },
                if soft { 0.16 } else { 0.22 },
                if !soft { Some(0.36) } else { None },
            ),
        };
        self.ensure_running();
        if let Ok(mut st) = self.dsp.lock() {
            if st.muted {
                return;
            }
            st.spawn(kind, dur, 1.0);
            if let Some(d_s) = repeat {
                st.delayed = Some(DelayedTrigger { delay_s: d_s, kind, gain: 0.8 });
            }
        }
    }

    pub fn play_paw(&mut self, side: SwatSide) {
        let now = std::time::Instant::now();
        if let Some(prev) = self.last_paw_at {
            if now.duration_since(prev) < std::time::Duration::from_millis(45) {
                return;
            }
        }
        self.last_paw_at = Some(now);
        let double = side == SwatSide::Both;
        self.ensure_running();
        if let Ok(mut st) = self.dsp.lock() {
            if !st.muted {
                st.spawn(VoiceKind::PawPat { double }, if double { 0.16 } else { 0.11 }, 1.0);
            }
        }
    }

    pub fn on_state_change(&mut self, prev: PetState, next: PetState, now_ms: f64) {
        if next == PetState::Stretch {
            self.ensure_running();
            if let Ok(mut st) = self.dsp.lock() {
                if !st.muted {
                    st.spawn(VoiceKind::StretchRub { drop: false }, 0.22, 0.9);
                }
            }
        } else if prev == PetState::Stretch && next != PetState::SpinFall {
            self.ensure_running();
            if let Ok(mut st) = self.dsp.lock() {
                if !st.muted {
                    st.spawn(VoiceKind::StretchRub { drop: true }, 0.15, 0.85);
                }
            }
        }
        if next == PetState::SpinFall {
            self.ensure_running();
            if let Ok(mut st) = self.dsp.lock() {
                if !st.muted {
                    st.spawn(VoiceKind::FallWhoosh, 1.25, 1.0);
                }
            }
        }
        if next == PetState::Sleep {
            self.sleep_started_ms = now_ms;
        }
    }

    pub fn update_loops(&mut self, state: PetState, now_ms: f64) {
        let happy_on = state == PetState::Purr360;
        let roll_on = state == PetState::Roll;
        let sleep_on = state == PetState::Sleep && (now_ms - self.sleep_started_ms) < 14_000.0;
        let any_on = happy_on || roll_on || sleep_on;
        if any_on {
            self.ensure_running();
        }
        let mut should_stop = false;
        if let Ok(mut st) = self.dsp.lock() {
            let rate = self.coat.pitch_rate();
            st.loops[0].target = if happy_on && !st.muted { 1.0 } else { 0.0 };
            st.loops[0].rate = rate;
            st.loops[1].target = if roll_on && !st.muted { 1.0 } else { 0.0 };
            st.loops[2].target = if sleep_on && !st.muted { 1.0 } else { 0.0 };
            if st.silent_samples > (SAMPLE_RATE * 1.5) as u32 && !any_on {
                should_stop = true;
            }
        }
        if should_stop {
            self.stop_unit();
        }
    }
}

impl Drop for AudioEngine {
    fn drop(&mut self) {
        self.stop_unit();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn play_paw_debounces_within_45ms() {
        let mut audio = AudioEngine::new(CoatId::BlackCat, false, 0.5);
        audio.play_paw(SwatSide::Left);
        let t1 = audio.last_paw_at.expect("first play_paw should record timestamp");

        audio.play_paw(SwatSide::Left);
        assert_eq!(audio.last_paw_at, Some(t1), "immediate duplicate within 45ms must be ignored");

        std::thread::sleep(std::time::Duration::from_millis(55));
        audio.play_paw(SwatSide::Right);
        let t2 = audio.last_paw_at.expect("play_paw after >45ms should record timestamp");
        assert!(t2 > t1, "call after 45ms should not be debounced");
    }
}
