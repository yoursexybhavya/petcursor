use crate::controller::{PetState, SwatSide};
use crate::math::clamp;
use crate::pose::{AnimalKind, CoatId, PetAppearance, SpeciesId};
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

static SOUND_PAK: &[u8] = include_bytes!("../assets/sounds.pak");

const fn decode_ulaw_byte(u: u8) -> f32 {
    let u = !u;
    let sign = if (u & 0x80) != 0 { -1.0 } else { 1.0 };
    let exp = ((u >> 4) & 0x07) as i32;
    let mant = (u & 0x0F) as i32;
    let mag = (((mant << 3) + 0x84) << exp) - 0x84;
    sign * (mag as f32 / 32768.0)
}

const fn make_ulaw_lut() -> [f32; 256] {
    let mut lut = [0.0f32; 256];
    let mut i = 0;
    while i < 256 {
        lut[i] = decode_ulaw_byte(i as u8);
        i += 1;
    }
    lut
}

static ULAW_LUT: [f32; 256] = make_ulaw_lut();

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum SoundClip {
    Meow1 = 0,
    Meow2,
    Meow3,
    Meow4,
    Mew1,
    Mew2,
    Pat,
    Pats,
    Rub,
    Drop,
    Fall,
    Roll,
    Purr,
    Sleep,
    Bark1,
    Bark2,
    Bark3,
    Bark4,
    Boof1,
    Boof2,
    Squeak1,
    Squeak2,
    Squeak3,
    Squeak4,
    Peep1,
    Peep2,
    Pant,
    DogSleep,
    HamSleep,
    Nibble,
    Arf1,
    Arf2,
    Arf3,
    Ruff1,
    Ruff2,
    Ruff3,
    Thump1,
    Thump2,
    Thump3,
    ThumpLow1,
    ThumpLow2,
    Munch,
    RabbitSleep,
    SiameseMeow1,
    KittenMew1,
    PurrDeep,
    LionRoar1,
    LionRoar2,
    LionGrunt,
    TigerRoar1,
    TigerRoar2,
    TigerChuff,
    WolfHowl1,
    WolfHowl2,
    FoxBark1,
    FoxBark2,
    LionGrunt2,
    CapyChirp2,
    GiantPanda1,
    RedPanda1,
    CapyChirp1,
    BambooMunch,
    DuckQuack1,
    DuckQuack2,
    FrogCroak1,
    FrogCroak2,
    FrogChorus,
    PenguinCall1,
    PenguinCall2,
    WaterBloop1,
    WaterBloop2,
    WaterSplash,
    WaterLoop,
    ShellClick1,
    ShellClick2,
    ShellClack,
    LeafScurry1,
    GravelTap,
    ShellClick3,
}

impl SoundClip {
    pub const ALL_COUNT: usize = 79;

    fn loop_window_s(self) -> (f32, f32) {
        match self {
            SoundClip::Roll => (0.10, 0.46),
            SoundClip::Purr => (0.10, 8.03263),
            SoundClip::Sleep => (0.10, 5.37363),
            SoundClip::Pant => (0.10, 2.02249),
            SoundClip::DogSleep => (0.10, 5.93),
            SoundClip::HamSleep => (0.10, 4.25333),
            SoundClip::Nibble => (0.10, 2.071),
            SoundClip::Munch => (0.10, 2.27601),
            SoundClip::RabbitSleep => (0.10, 3.47172),
            SoundClip::PurrDeep => (0.10, 2.60),
            SoundClip::BambooMunch => (0.08, 1.45),
            SoundClip::FrogChorus => (0.10, 1.70),
            SoundClip::WaterLoop => (0.10, 2.15),
            SoundClip::LeafScurry1 => (0.06, 0.50),
            _ => (0.05, 0.25),
        }
    }
}

pub fn clip_samples(clip: SoundClip) -> Option<(&'static [u8], f32)> {
    let idx = clip as usize;
    if SOUND_PAK.len() < 12 || &SOUND_PAK[0..8] != b"PCSND001" {
        return None;
    }
    let count = u32::from_le_bytes(SOUND_PAK[8..12].try_into().ok()?) as usize;
    if idx >= count {
        return None;
    }
    let base = 12 + idx * 12;
    let entry = SOUND_PAK.get(base..base + 12)?;
    let off = u32::from_le_bytes(entry[0..4].try_into().ok()?) as usize;
    let len = u32::from_le_bytes(entry[4..8].try_into().ok()?) as usize;
    let peak_scale = f32::from_le_bytes(entry[8..12].try_into().ok()?);
    SOUND_PAK.get(off..off.saturating_add(len)).map(|s| (s, peak_scale))
}

#[inline]
pub fn sample_clip_lerp(bytes: &[u8], peak_scale: f32, pos: f32) -> f32 {
    if bytes.is_empty() || pos < 0.0 {
        return 0.0;
    }
    let i0 = pos as usize;
    if i0 >= bytes.len() {
        return 0.0;
    }
    let frac = pos - i0 as f32;
    let s0 = ULAW_LUT[bytes[i0] as usize];
    let s1 = bytes.get(i0 + 1).map_or(s0, |&b| ULAW_LUT[b as usize]);
    (s0 + (s1 - s0) * frac) * peak_scale
}

struct AnimalVoiceSpec {
    loud: &'static [SoundClip],
    soft: &'static [SoundClip],
    happy: SoundClip,
    sleep: SoundClip,
    wait_s: f32,
    again_s: Option<f32>,
}

fn voice_spec_species(species: SpeciesId) -> AnimalVoiceSpec {
    match species {
        SpeciesId::Siamese | SpeciesId::Ragdoll => AnimalVoiceSpec {
            loud: &[SoundClip::SiameseMeow1, SoundClip::Meow2, SoundClip::Meow3],
            soft: &[SoundClip::Mew1, SoundClip::Mew2],
            happy: SoundClip::PurrDeep,
            sleep: SoundClip::Sleep,
            wait_s: 0.0,
            again_s: None,
        },
        SpeciesId::MaineCoon | SpeciesId::Bengal => AnimalVoiceSpec {
            loud: &[SoundClip::Meow1, SoundClip::KittenMew1, SoundClip::Meow4],
            soft: &[SoundClip::TigerChuff, SoundClip::Mew2],
            happy: SoundClip::PurrDeep,
            sleep: SoundClip::Sleep,
            wait_s: 0.0,
            again_s: None,
        },
        SpeciesId::Persian | SpeciesId::Sphynx | SpeciesId::Munchkin | SpeciesId::ScottishFold | SpeciesId::JapaneseBobtail => AnimalVoiceSpec {
            loud: &[SoundClip::KittenMew1, SoundClip::Mew1, SoundClip::Meow2],
            soft: &[SoundClip::Mew1, SoundClip::Mew2],
            happy: SoundClip::Purr,
            sleep: SoundClip::Sleep,
            wait_s: 0.0,
            again_s: None,
        },
        SpeciesId::Shorthair | SpeciesId::BritishShorthair => AnimalVoiceSpec {
            loud: &[SoundClip::Meow1, SoundClip::Meow2, SoundClip::Meow3, SoundClip::Meow4],
            soft: &[SoundClip::Mew1, SoundClip::Mew2],
            happy: SoundClip::Purr,
            sleep: SoundClip::Sleep,
            wait_s: 0.0,
            again_s: None,
        },
        SpeciesId::BrownDog | SpeciesId::BorderCollie | SpeciesId::GoldenRetriever => AnimalVoiceSpec {
            loud: &[SoundClip::Bark1, SoundClip::Bark2, SoundClip::Bark3, SoundClip::Bark4],
            soft: &[SoundClip::Boof1, SoundClip::Boof2],
            happy: SoundClip::Pant,
            sleep: SoundClip::DogSleep,
            wait_s: 0.0,
            again_s: Some(0.36),
        },
        SpeciesId::Pug => AnimalVoiceSpec {
            loud: &[SoundClip::Arf1, SoundClip::Arf2, SoundClip::Arf3],
            soft: &[SoundClip::Boof1, SoundClip::Boof2],
            happy: SoundClip::Pant,
            sleep: SoundClip::DogSleep,
            wait_s: 0.0,
            again_s: Some(0.36),
        },
        SpeciesId::Spitz | SpeciesId::JackRussell => AnimalVoiceSpec {
            loud: &[SoundClip::Arf1, SoundClip::Ruff1, SoundClip::Arf2],
            soft: &[SoundClip::Boof1, SoundClip::Boof2],
            happy: SoundClip::Pant,
            sleep: SoundClip::DogSleep,
            wait_s: 0.0,
            again_s: Some(0.30),
        },
        SpeciesId::Dachshund => AnimalVoiceSpec {
            loud: &[SoundClip::Ruff1, SoundClip::Ruff2, SoundClip::Ruff3],
            soft: &[SoundClip::Boof1, SoundClip::Boof2],
            happy: SoundClip::Pant,
            sleep: SoundClip::DogSleep,
            wait_s: 0.0,
            again_s: Some(0.36),
        },
        SpeciesId::JumpingSpider | SpeciesId::Tarantula | SpeciesId::BlackWidowSpider => AnimalVoiceSpec {
            loud: &[SoundClip::ShellClick2, SoundClip::ShellClick1, SoundClip::ShellClick3],
            soft: &[SoundClip::GravelTap, SoundClip::ShellClick2],
            happy: SoundClip::LeafScurry1,
            sleep: SoundClip::HamSleep,
            wait_s: 0.0,
            again_s: Some(0.16),
        },
        SpeciesId::GoldenHamster => AnimalVoiceSpec {
            loud: &[SoundClip::Squeak1, SoundClip::Squeak2, SoundClip::Squeak3, SoundClip::Squeak4],
            soft: &[SoundClip::Peep1, SoundClip::Peep2],
            happy: SoundClip::Nibble,
            sleep: SoundClip::HamSleep,
            wait_s: 0.0,
            again_s: Some(0.30),
        },
        SpeciesId::GreyMouse => AnimalVoiceSpec {
            loud: &[SoundClip::Squeak2, SoundClip::CapyChirp2, SoundClip::Peep1, SoundClip::Peep2],
            soft: &[SoundClip::Peep1, SoundClip::Peep2],
            happy: SoundClip::Nibble,
            sleep: SoundClip::HamSleep,
            wait_s: 0.0,
            again_s: Some(0.24),
        },
        SpeciesId::GreyRabbit => AnimalVoiceSpec {
            loud: &[SoundClip::Thump1, SoundClip::Thump2, SoundClip::Thump3],
            soft: &[SoundClip::ThumpLow1, SoundClip::ThumpLow2],
            happy: SoundClip::Munch,
            sleep: SoundClip::RabbitSleep,
            wait_s: 0.10,
            again_s: Some(0.36),
        },
        SpeciesId::Tiger => AnimalVoiceSpec {
            loud: &[SoundClip::TigerRoar1, SoundClip::TigerRoar2],
            soft: &[SoundClip::TigerChuff, SoundClip::LionGrunt2],
            happy: SoundClip::PurrDeep,
            sleep: SoundClip::DogSleep,
            wait_s: 0.0,
            again_s: None,
        },
        SpeciesId::Lion => AnimalVoiceSpec {
            loud: &[SoundClip::LionRoar1, SoundClip::LionRoar2],
            soft: &[SoundClip::LionGrunt, SoundClip::LionGrunt2],
            happy: SoundClip::PurrDeep,
            sleep: SoundClip::DogSleep,
            wait_s: 0.0,
            again_s: None,
        },
        SpeciesId::Wolf => AnimalVoiceSpec {
            loud: &[SoundClip::WolfHowl1, SoundClip::WolfHowl2],
            soft: &[SoundClip::Boof1, SoundClip::Boof2],
            happy: SoundClip::Pant,
            sleep: SoundClip::DogSleep,
            wait_s: 0.0,
            again_s: None,
        },
        SpeciesId::Panda => AnimalVoiceSpec {
            loud: &[SoundClip::GiantPanda1, SoundClip::CapyChirp1],
            soft: &[SoundClip::CapyChirp2, SoundClip::Peep1],
            happy: SoundClip::BambooMunch,
            sleep: SoundClip::DogSleep,
            wait_s: 0.0,
            again_s: Some(0.38),
        },
        SpeciesId::Penguin => AnimalVoiceSpec {
            loud: &[SoundClip::PenguinCall1, SoundClip::PenguinCall2],
            soft: &[SoundClip::PenguinCall2, SoundClip::Peep2],
            happy: SoundClip::WaterLoop,
            sleep: SoundClip::Sleep,
            wait_s: 0.0,
            again_s: None,
        },
        SpeciesId::Capybara => AnimalVoiceSpec {
            loud: &[SoundClip::CapyChirp1, SoundClip::CapyChirp2],
            soft: &[SoundClip::CapyChirp2, SoundClip::Peep1],
            happy: SoundClip::BambooMunch,
            sleep: SoundClip::Sleep,
            wait_s: 0.0,
            again_s: Some(0.32),
        },
        SpeciesId::Axolotl => AnimalVoiceSpec {
            loud: &[SoundClip::WaterBloop1, SoundClip::WaterBloop2],
            soft: &[SoundClip::WaterBloop1, SoundClip::WaterSplash],
            happy: SoundClip::WaterLoop,
            sleep: SoundClip::WaterLoop,
            wait_s: 0.0,
            again_s: Some(0.28),
        },
        SpeciesId::Fox => AnimalVoiceSpec {
            loud: &[SoundClip::FoxBark1, SoundClip::FoxBark2],
            soft: &[SoundClip::Peep1, SoundClip::Peep2],
            happy: SoundClip::Pant,
            sleep: SoundClip::DogSleep,
            wait_s: 0.0,
            again_s: Some(0.30),
        },
        SpeciesId::RedPanda => AnimalVoiceSpec {
            loud: &[SoundClip::RedPanda1, SoundClip::CapyChirp1],
            soft: &[SoundClip::CapyChirp2, SoundClip::TigerChuff],
            happy: SoundClip::BambooMunch,
            sleep: SoundClip::Sleep,
            wait_s: 0.0,
            again_s: None,
        },
        SpeciesId::Duck => AnimalVoiceSpec {
            loud: &[SoundClip::DuckQuack1, SoundClip::DuckQuack2],
            soft: &[SoundClip::DuckQuack2, SoundClip::Peep2],
            happy: SoundClip::WaterLoop,
            sleep: SoundClip::Sleep,
            wait_s: 0.0,
            again_s: None,
        },
        SpeciesId::Frog => AnimalVoiceSpec {
            loud: &[SoundClip::FrogCroak1, SoundClip::FrogCroak2],
            soft: &[SoundClip::FrogCroak1, SoundClip::WaterBloop1],
            happy: SoundClip::FrogChorus,
            sleep: SoundClip::WaterLoop,
            wait_s: 0.0,
            again_s: Some(0.24),
        },
        SpeciesId::Crab | SpeciesId::HermitCrab => AnimalVoiceSpec {
            loud: &[SoundClip::ShellClack, SoundClip::ShellClick3, SoundClip::ShellClick1],
            soft: &[SoundClip::ShellClick1, SoundClip::GravelTap],
            happy: SoundClip::WaterLoop,
            sleep: SoundClip::WaterLoop,
            wait_s: 0.0,
            again_s: Some(0.18),
        },
    }
}

fn voice_spec(kind: AnimalKind) -> AnimalVoiceSpec {
    match kind {
        AnimalKind::Cat => voice_spec_species(SpeciesId::Shorthair),
        AnimalKind::Dog => voice_spec_species(SpeciesId::BrownDog),
        AnimalKind::Pug => voice_spec_species(SpeciesId::Pug),
        AnimalKind::Dachshund => voice_spec_species(SpeciesId::Dachshund),
        AnimalKind::Hamster => voice_spec_species(SpeciesId::GoldenHamster),
        AnimalKind::Rabbit => voice_spec_species(SpeciesId::GreyRabbit),
        AnimalKind::Tiger => voice_spec_species(SpeciesId::Tiger),
        AnimalKind::Lion => voice_spec_species(SpeciesId::Lion),
        AnimalKind::Wolf => voice_spec_species(SpeciesId::Wolf),
        AnimalKind::Fox => voice_spec_species(SpeciesId::Fox),
        AnimalKind::RedPanda => voice_spec_species(SpeciesId::RedPanda),
        AnimalKind::Panda => voice_spec_species(SpeciesId::Panda),
        AnimalKind::Capybara => voice_spec_species(SpeciesId::Capybara),
        AnimalKind::Penguin => voice_spec_species(SpeciesId::Penguin),
        AnimalKind::Duck => voice_spec_species(SpeciesId::Duck),
        AnimalKind::Frog => voice_spec_species(SpeciesId::Frog),
        AnimalKind::Axolotl => voice_spec_species(SpeciesId::Axolotl),
        AnimalKind::Mouse => voice_spec_species(SpeciesId::GreyMouse),
        AnimalKind::Spider => voice_spec_species(SpeciesId::JumpingSpider),
        AnimalKind::Crab => voice_spec_species(SpeciesId::Crab),
        AnimalKind::HermitCrab => voice_spec_species(SpeciesId::HermitCrab),
    }
}

#[derive(Copy, Clone)]
struct SampleVoice {
    active: bool,
    clip: SoundClip,
    pos: f32,
    rate: f32,
    gain: f32,
    is_fall: bool,
}

impl Default for SampleVoice {
    fn default() -> Self {
        Self {
            active: false,
            clip: SoundClip::Pat,
            pos: 0.0,
            rate: 1.0,
            gain: 1.0,
            is_fall: false,
        }
    }
}

#[derive(Copy, Clone)]
struct SampleLoop {
    clip: SoundClip,
    env: f32,
    target: f32,
    rate: f32,
    fade_in_s: f32,
    fade_out_s: f32,
    pos: f32,
}

impl SampleLoop {
    const fn new(clip: SoundClip, fade_in_s: f32, fade_out_s: f32) -> Self {
        Self {
            clip,
            env: 0.0,
            target: 0.0,
            rate: 1.0,
            fade_in_s,
            fade_out_s,
            pos: 0.10 * SAMPLE_RATE,
        }
    }
}

#[derive(Copy, Clone)]
struct DelayedClip {
    delay_s: f32,
    clip: SoundClip,
    rate: f32,
    gain: f32,
    animal: AnimalKind,
}

struct DspState {
    voices: [SampleVoice; 8],
    loops: [SampleLoop; 3], // 0: Happy, 1: Roll, 2: Sleep
    delayed: [Option<DelayedClip>; 2],
    master_gain: f32,
    muted: bool,
    silent_samples: u32,
    kind: AnimalKind,
}

impl DspState {
    fn new() -> Self {
        Self {
            voices: [SampleVoice::default(); 8],
            loops: [
                SampleLoop::new(SoundClip::Purr, 0.35, 0.60),
                SampleLoop::new(SoundClip::Roll, 0.08, 0.12),
                SampleLoop::new(SoundClip::Sleep, 1.20, 1.60),
            ],
            delayed: [None, None],
            master_gain: 0.5,
            muted: false,
            silent_samples: 0,
            kind: AnimalKind::Cat,
        }
    }

    fn spawn(&mut self, clip: SoundClip, rate: f32, gain: f32, is_fall: bool) {
        if is_fall {
            for v in &mut self.voices {
                if v.is_fall {
                    v.active = false;
                }
            }
        }
        let slot = self.voices.iter().position(|v| !v.active).unwrap_or(0);
        self.voices[slot] = SampleVoice {
            active: true,
            clip,
            pos: 0.0,
            rate: rate.clamp(0.4, 2.0),
            gain,
            is_fall,
        };
        self.silent_samples = 0;
    }

    fn schedule(&mut self, delay_s: f32, clip: SoundClip, rate: f32, gain: f32, animal: AnimalKind) {
        let idx = usize::from(self.delayed[0].is_some());
        self.delayed[idx] = Some(DelayedClip {
            delay_s,
            clip,
            rate,
            gain,
            animal,
        });
    }

    fn set_loop(&mut self, slot: usize, clip: SoundClip, on: bool, rate: f32, fade_in_s: f32, fade_out_s: f32) {
        let lp = &mut self.loops[slot];
        if lp.clip != clip {
            lp.clip = clip;
            lp.env = 0.0;
            lp.pos = clip.loop_window_s().0 * SAMPLE_RATE;
        }
        lp.fade_in_s = fade_in_s;
        lp.fade_out_s = fade_out_s;
        if on {
            lp.rate = rate.clamp(0.5, 1.8);
            lp.target = 1.0;
        } else {
            lp.target = 0.0;
        }
    }

    fn render(&mut self, out_l: &mut [f32], out_r: &mut [f32]) {
        let dt = 1.0 / SAMPLE_RATE;
        let block_s = out_l.len() as f32 * dt;
        for slot in 0..self.delayed.len() {
            if let Some(mut d) = self.delayed[slot].take() {
                d.delay_s -= block_s;
                if d.delay_s <= 0.0 {
                    if !self.muted && d.animal == self.kind {
                        self.spawn(d.clip, d.rate, d.gain, false);
                    }
                } else {
                    self.delayed[slot] = Some(d);
                }
            }
        }

        let gain = if self.muted { 0.0 } else { self.master_gain };
        let mut any_sound = false;

        for i in 0..out_l.len() {
            let mut sum = 0.0f32;

            for v in &mut self.voices {
                if !v.active {
                    continue;
                }
                let Some((bytes, peak_scale)) = clip_samples(v.clip) else {
                    v.active = false;
                    continue;
                };
                if (v.pos as usize) >= bytes.len() {
                    v.active = false;
                    continue;
                }
                any_sound = true;
                sum += sample_clip_lerp(bytes, peak_scale, v.pos) * v.gain;
                v.pos += v.rate;
            }

            for lp in &mut self.loops {
                let dur = if lp.target > lp.env { lp.fade_in_s } else { lp.fade_out_s }.max(0.02);
                let step = dt / dur;
                if lp.target > lp.env {
                    lp.env = (lp.env + step).min(lp.target);
                } else {
                    lp.env = (lp.env - step).max(lp.target);
                }
                if lp.env < 1e-4 {
                    lp.env = 0.0;
                    continue;
                }
                let Some((bytes, peak_scale)) = clip_samples(lp.clip) else {
                    lp.env = 0.0;
                    continue;
                };
                let (ls_s, ll_s) = lp.clip.loop_window_s();
                let max_pos = (bytes.len().saturating_sub(2)) as f32;
                let loop_start = (ls_s * SAMPLE_RATE).clamp(0.0, max_pos);
                let loop_end = ((ls_s + ll_s) * SAMPLE_RATE).clamp(loop_start + 64.0, max_pos);
                if lp.pos < loop_start || lp.pos >= loop_end {
                    lp.pos = loop_start;
                }
                let mut s = sample_clip_lerp(bytes, peak_scale, lp.pos);
                // Short 4ms crossfade at loop seam so wraparound is clickless even with rate != 1.0
                let xfade = 176.0f32.min((loop_end - loop_start) * 0.2);
                if lp.pos > loop_end - xfade && xfade > 1.0 {
                    let w = ((lp.pos - (loop_end - xfade)) / xfade).clamp(0.0, 1.0);
                    let s_wrap = sample_clip_lerp(bytes, peak_scale, loop_start - (loop_end - lp.pos));
                    s = s * (1.0 - w) + s_wrap * w;
                }
                any_sound = true;
                sum += s * lp.env;
                lp.pos += lp.rate;
                if lp.pos >= loop_end {
                    lp.pos -= loop_end - loop_start;
                }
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

pub struct AudioEngine {
    dsp: Arc<Mutex<DspState>>,
    sink: platform_audio::Sink,
    coat: CoatId,
    appearance: PetAppearance,
    sleep_started_ms: f64,
    last_meow_ms: f64,
    last_paw_at: Option<std::time::Instant>,
    loud_idx: usize,
    rng: u32,
}

impl AudioEngine {
    pub fn new(coat: CoatId, enabled: bool, volume: f32) -> Self {
        let appearance = coat.to_appearance();
        let dsp = Arc::new(Mutex::new(DspState::new()));
        if let Ok(mut st) = dsp.lock() {
            st.muted = !enabled;
            st.master_gain = clamp(volume, 0.0, 1.0);
            st.kind = appearance.species.animal();
        }
        let sink = platform_audio::Sink::new(dsp.clone());
        Self {
            dsp,
            sink,
            coat,
            appearance,
            sleep_started_ms: -1e9,
            last_meow_ms: -1e9,
            last_paw_at: None,
            loud_idx: 0,
            rng: 0x9E37_79B9,
        }
    }

    pub fn new_pet(appearance: PetAppearance, enabled: bool, volume: f32) -> Self {
        let mut eng = Self::new(appearance.to_coat_fallback(), enabled, volume);
        eng.set_appearance(appearance);
        eng
    }

    pub fn set_appearance(&mut self, appearance: PetAppearance) {
        self.appearance = appearance;
        self.coat = appearance.to_coat_fallback();
        if let Ok(mut st) = self.dsp.lock() {
            st.kind = appearance.species.animal();
            let spec = voice_spec_species(appearance.species);
            if st.loops[0].clip != spec.happy {
                st.loops[0].target = 0.0;
                st.loops[0].fade_out_s = 0.15;
            }
            if st.loops[2].clip != spec.sleep {
                st.loops[2].target = 0.0;
                st.loops[2].fade_out_s = 0.15;
            }
        }
    }

    fn next_rand(&mut self) -> u32 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        x
    }

    fn jitter(&mut self, vary: f32) -> f32 {
        let u = (self.next_rand() & 0xFFFF) as f32 / 65535.0;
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
        self.set_appearance(coat.to_appearance());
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
                st.delayed = [None, None];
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
        let animal = self.appearance.species.animal();
        let spec = voice_spec_species(self.appearance.species);
        let pitch = self.appearance.species.pitch_rate(self.appearance.coat_preset);
        let rate1 = pitch * self.jitter(0.1);
        let clip1 = if loud > 0.5 {
            let step = 1 + ((self.next_rand() % 2) as usize);
            self.loud_idx = (self.loud_idx + step) % spec.loud.len();
            spec.loud[self.loud_idx]
        } else {
            let idx = (self.next_rand() as usize) % spec.soft.len();
            spec.soft[idx]
        };
        let clip2 = spec.loud[(self.loud_idx + 1) % spec.loud.len()];
        let rate2 = self.jitter(0.1);

        self.ensure_running();
        if let Ok(mut st) = self.dsp.lock() {
            if st.muted {
                return;
            }
            if spec.wait_s > 0.0 {
                st.schedule(spec.wait_s, clip1, rate1, 1.0, animal);
            } else {
                st.spawn(clip1, rate1, 1.0, false);
            }
            if loud > 0.5 {
                if let Some(again_s) = spec.again_s {
                    st.schedule(spec.wait_s + again_s, clip2, rate2, 0.8, animal);
                }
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
        let clip = match self.appearance.species.animal() {
            AnimalKind::Spider => if side == SwatSide::Both { SoundClip::ShellClick1 } else { SoundClip::GravelTap },
            AnimalKind::Crab | AnimalKind::HermitCrab => if side == SwatSide::Both { SoundClip::ShellClack } else { SoundClip::ShellClick1 },
            AnimalKind::Duck | AnimalKind::Axolotl | AnimalKind::Frog => SoundClip::WaterSplash,
            _ => if side == SwatSide::Both { SoundClip::Pats } else { SoundClip::Pat },
        };
        let rate = self.jitter(0.16);
        self.ensure_running();
        if let Ok(mut st) = self.dsp.lock() {
            if !st.muted {
                st.spawn(clip, rate, 1.0, false);
            }
        }
    }

    pub fn on_state_change(&mut self, prev: PetState, next: PetState, now_ms: f64) {
        let rate = self.jitter(0.1);
        if next == PetState::Stretch {
            self.ensure_running();
            if let Ok(mut st) = self.dsp.lock() {
                if !st.muted {
                    st.spawn(SoundClip::Rub, rate, 1.0, false);
                }
            }
        } else if prev == PetState::Stretch && next != PetState::SpinFall {
            self.ensure_running();
            if let Ok(mut st) = self.dsp.lock() {
                if !st.muted {
                    st.spawn(SoundClip::Drop, rate, 1.0, false);
                }
            }
        }
        if next == PetState::SpinFall {
            self.ensure_running();
            if let Ok(mut st) = self.dsp.lock() {
                if !st.muted {
                    st.spawn(SoundClip::Fall, 1.0, 1.0, true);
                }
            }
        }
        if next == PetState::Sleep {
            self.sleep_started_ms = now_ms;
        }
    }

    pub fn update_loops(&mut self, state: PetState, now_ms: f64) {
        let spec = voice_spec_species(self.appearance.species);
        let happy_on = state == PetState::Purr360;
        let roll_on = state == PetState::Roll;
        let sleep_on = state == PetState::Sleep && (now_ms - self.sleep_started_ms) < 14_000.0;
        let any_on = happy_on || roll_on || sleep_on;
        if any_on {
            self.ensure_running();
        }
        let mut should_stop = false;
        if let Ok(mut st) = self.dsp.lock() {
            let muted = st.muted;
            let rate = self.appearance.species.pitch_rate(self.appearance.coat_preset);
            st.set_loop(0, spec.happy, happy_on && !muted, rate, 0.35, 0.60);
            st.set_loop(1, SoundClip::Roll, roll_on && !muted, 1.0, 0.08, 0.12);
            st.set_loop(2, spec.sleep, sleep_on && !muted, rate, 1.20, 1.60);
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

    #[test]
    fn sound_pak_contains_all_2_0_clips_and_renders_audio() {
        for i in 0..SoundClip::ALL_COUNT {
            let clip: SoundClip = unsafe { std::mem::transmute(i) };
            let (bytes, gain) = clip_samples(clip).expect("clip should exist in assets/sounds.pak");
            assert!(bytes.len() > 4000, "clip {clip:?} too short ({} bytes)", bytes.len());
            assert!(gain > 0.05 && gain < 2.0, "invalid gain scale {gain} for {clip:?}");
            let mut max_amp = 0.0f32;
            for pos in (0..bytes.len()).step_by(4) {
                max_amp = max_amp.max(sample_clip_lerp(bytes, gain, pos as f32).abs());
            }
            assert!(max_amp > 0.02, "clip {clip:?} appears silent");
        }

        // Verify voice rendering produces bounded non-zero audio for all 79 clips
        let mut fl = [0.0f32; 4096];
        let mut fr = [0.0f32; 4096];
        for i in 0..SoundClip::ALL_COUNT {
            let clip: SoundClip = unsafe { std::mem::transmute(i) };
            let (bytes, _) = clip_samples(clip).unwrap();
            let mut st = DspState::new();
            st.master_gain = 0.8;
            st.spawn(clip, 1.0, 1.0, false);
            let mut peak = 0.0f32;
            let blocks = (bytes.len() / 4096).clamp(1, 30);
            for _ in 0..blocks {
                st.render(&mut fl, &mut fr);
                peak = peak.max(fl.iter().fold(0.0f32, |m, &x| m.max(x.abs())));
            }
            assert!(peak > 0.005 && peak <= 0.96, "{clip:?} rendered peak={peak}");
        }
        for &coat in &CoatId::ALL {
            let mut st = DspState::new();
            st.master_gain = 0.8;
            st.kind = coat.animal();
            let spec = voice_spec(st.kind);
            st.spawn(spec.loud[0], coat.pitch_rate(), 1.0, false);
            st.render(&mut fl, &mut fr);
            let peak = fl.iter().fold(0.0f32, |m, &x| m.max(x.abs()));
            assert!(peak > 0.01 && peak <= 0.96, "{coat:?} rendered peak={peak}");
        }
        for &sp in &SpeciesId::ALL {
            let spec = voice_spec_species(sp);
            let mut st = DspState::new();
            st.master_gain = 0.8;
            st.kind = sp.animal();
            st.spawn(spec.loud[0], sp.pitch_rate(0), 1.0, false);
            let mut peak = 0.0f32;
            for _ in 0..8 {
                st.render(&mut fl, &mut fr);
                peak = peak.max(fl.iter().fold(0.0f32, |m, &x| m.max(x.abs())));
            }
            assert!(peak > 0.005 && peak <= 0.96, "{sp:?} vocal rendered peak={peak}");
        }
    }
}
