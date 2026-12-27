#![allow(dead_code)]

use std::collections::VecDeque;
use std::env;
use std::fs;
use std::io::{self, Read, Write};
use std::net::TcpStream;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;

pub type Xid = u32;

#[derive(Debug, Clone)]
pub enum XEvent {
    Expose { win: Xid },
    ConfigureNotify { win: Xid, x: i32, y: i32, w: u16, h: u16 },
    MotionNotify { win: Xid, x: i16, y: i16 },
    ButtonPress { win: Xid, button: u8, x: i16, y: i16, state: u16, time: u32 },
    ButtonRelease { win: Xid, button: u8, x: i16, y: i16, state: u16, time: u32 },
    LeaveNotify { win: Xid },
    DeleteWindow { win: Xid },
    RawButtonPress { detail: u32 },
    RawButtonRelease { detail: u32 },
    RawMotion,
    RawVolumeKey(f32),
}

enum Stream {
    Unix(UnixStream),
    Tcp(TcpStream),
}

impl Stream {
    fn read_exact(&mut self, buf: &mut [u8]) -> io::Result<()> {
        match self {
            Stream::Unix(s) => s.read_exact(buf),
            Stream::Tcp(s) => s.read_exact(buf),
        }
    }

    fn write_all(&mut self, buf: &[u8]) -> io::Result<()> {
        match self {
            Stream::Unix(s) => s.write_all(buf),
            Stream::Tcp(s) => s.write_all(buf),
        }
    }

    fn set_nonblocking(&self, nonblocking: bool) -> io::Result<()> {
        match self {
            Stream::Unix(s) => s.set_nonblocking(nonblocking),
            Stream::Tcp(s) => s.set_nonblocking(nonblocking),
        }
    }
}

pub struct DisplayConn {
    stream: Stream,
    seq: u16,
    xid_base: u32,
    xid_mask: u32,
    xid_next: u32,
    max_req_bytes: usize,
    pub root: Xid,
    pub root_visual: u32,
    pub root_depth: u8,
    pub default_colormap: Xid,
    pub screen_w: u16,
    pub screen_h: u16,
    pub argb_visual: Option<u32>,
    pub argb_colormap: Option<Xid>,
    pub argb_depth: u8,
    shape_opcode: Option<u8>,
    xfixes_opcode: Option<u8>,
    xi_opcode: Option<u8>,
    wm_protocols: Xid,
    wm_delete_window: Xid,
    xdnd_selection: Xid,
    utf8_string: Xid,
    net_wm_name: Xid,
    net_wm_icon: Xid,
    net_active_window: Xid,
    net_wm_state: Xid,
    net_wm_state_fullscreen: Xid,
    vol_up_kc: u8,
    vol_down_kc: u8,
    vol_mute_kc: u8,
    cursor_hidden: bool,
    events: VecDeque<XEvent>,
}

fn pad4(n: usize) -> usize {
    (4 - (n & 3)) & 3
}

fn push_u16(b: &mut Vec<u8>, v: u16) {
    b.extend_from_slice(&v.to_le_bytes());
}

fn push_i16(b: &mut Vec<u8>, v: i16) {
    b.extend_from_slice(&v.to_le_bytes());
}

fn push_u32(b: &mut Vec<u8>, v: u32) {
    b.extend_from_slice(&v.to_le_bytes());
}

fn get_u16(b: &[u8], o: usize) -> u16 {
    u16::from_le_bytes([b[o], b[o + 1]])
}

fn get_i16(b: &[u8], o: usize) -> i16 {
    i16::from_le_bytes([b[o], b[o + 1]])
}

fn get_u32(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}

fn read_xauth(disp_num: &str, is_tcp: bool) -> (Vec<u8>, Vec<u8>) {
    let path = env::var_os("XAUTHORITY")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".Xauthority")));
    let Some(path) = path else {
        return (Vec::new(), Vec::new());
    };
    let Ok(data) = fs::read(path) else {
        return (Vec::new(), Vec::new());
    };
    let mut i = 0usize;
    let mut fallback: Option<(Vec<u8>, Vec<u8>)> = None;
    while i + 2 <= data.len() {
        let fam = u16::from_be_bytes([data[i], data[i + 1]]);
        i += 2;
        let read_str = |idx: &mut usize| -> Option<&[u8]> {
            if *idx + 2 > data.len() {
                return None;
            }
            let len = u16::from_be_bytes([data[*idx], data[*idx + 1]]) as usize;
            *idx += 2;
            if *idx + len > data.len() {
                return None;
            }
            let s = &data[*idx..*idx + len];
            *idx += len;
            Some(s)
        };
        let Some(_addr) = read_str(&mut i) else { break };
        let Some(num) = read_str(&mut i) else { break };
        let Some(name) = read_str(&mut i) else { break };
        let Some(cookie) = read_str(&mut i) else { break };
        if name == b"MIT-MAGIC-COOKIE-1" && (num == disp_num.as_bytes() || num.is_empty()) {
            let want_fam = if is_tcp { 0 } else { 256 };
            if fam == want_fam {
                return (name.to_vec(), cookie.to_vec());
            }
            if fallback.is_none() {
                fallback = Some((name.to_vec(), cookie.to_vec()));
            }
        }
    }
    fallback.unwrap_or_default()
}

fn connect_display() -> io::Result<(Stream, usize, String, bool)> {
    let display = env::var("DISPLAY").unwrap_or_else(|_| ":0".to_string());
    if display.starts_with('/') {
        let base = display.split('.').next().unwrap_or(&display);
        let disp_num = "0".to_string();
        if let Ok(s) = UnixStream::connect(&display) {
            return Ok((Stream::Unix(s), 0, disp_num, false));
        }
        let s = UnixStream::connect(base)?;
        return Ok((Stream::Unix(s), 0, disp_num, false));
    }
    let (host, rest) = display.split_once(':').unwrap_or(("", "0"));
    let (disp_str, screen_str) = rest.split_once('.').unwrap_or((rest, "0"));
    let disp_num: u16 = disp_str.parse().unwrap_or(0);
    let screen_idx: usize = screen_str.parse().unwrap_or(0);
    if host.is_empty() || host == "unix" {
        let sock_path = format!("/tmp/.X11-unix/X{disp_num}");
        if let Ok(s) = UnixStream::connect(&sock_path) {
            return Ok((Stream::Unix(s), screen_idx, disp_num.to_string(), false));
        }
        #[cfg(target_os = "linux")]
        {
            use std::os::linux::net::SocketAddrExt;
            use std::os::unix::net::SocketAddr;
            if let Ok(addr) = SocketAddr::from_abstract_name(sock_path.as_bytes()) {
                if let Ok(s) = UnixStream::connect_addr(&addr) {
                    return Ok((Stream::Unix(s), screen_idx, disp_num.to_string(), false));
                }
            }
        }
    }
    let tcp_host = if host.is_empty() || host == "unix" { "127.0.0.1" } else { host };
    let tcp = TcpStream::connect((tcp_host, 6000 + disp_num))?;
    Ok((Stream::Tcp(tcp), screen_idx, disp_num.to_string(), true))
}

impl DisplayConn {
    pub fn connect() -> io::Result<Self> {
        let (mut stream, screen_idx, disp_num, is_tcp) = connect_display()?;
        let (auth_name, auth_data) = read_xauth(&disp_num, is_tcp);

        let mut req = Vec::with_capacity(12 + auth_name.len() + auth_data.len() + 8);
        req.push(b'l');
        req.push(0);
        push_u16(&mut req, 11);
        push_u16(&mut req, 0);
        push_u16(&mut req, auth_name.len() as u16);
        push_u16(&mut req, auth_data.len() as u16);
        push_u16(&mut req, 0);
        req.extend_from_slice(&auth_name);
        req.resize(req.len() + pad4(auth_name.len()), 0);
        req.extend_from_slice(&auth_data);
        req.resize(req.len() + pad4(auth_data.len()), 0);
        stream.write_all(&req)?;

        let mut hdr = [0u8; 8];
        stream.read_exact(&mut hdr)?;
        let extra_words = get_u16(&hdr, 6) as usize;
        let mut body = vec![0u8; extra_words * 4];
        stream.read_exact(&mut body)?;
        if hdr[0] != 1 {
            let reason_len = (hdr[1] as usize).min(body.len());
            let reason = String::from_utf8_lossy(&body[..reason_len]);
            return Err(io::Error::new(io::ErrorKind::ConnectionRefused, format!("X11 setup failed: {reason}")));
        }

        // Release(0..4), base(4..8), mask(8..12), motion_buf(12..16), vendor_len(16..18),
        // max_req_len(18..20), num_roots(20), num_formats(21) ... fixed=32 in body after first 8 bytes
        let xid_base = get_u32(&body, 4);
        let xid_mask = get_u32(&body, 8);
        let vendor_len = get_u16(&body, 16) as usize;
        let max_req_words = get_u16(&body, 18) as usize;
        let max_req_bytes = if max_req_words > 0 { max_req_words * 4 } else { 65536 };
        let num_roots = body[20] as usize;
        let num_formats = body[21] as usize;

        let mut off = 32 + vendor_len + pad4(vendor_len) + num_formats * 8;
        let mut chosen_root = 0u32;
        let mut chosen_cmap = 0u32;
        let mut chosen_w = 1280u16;
        let mut chosen_h = 720u16;
        let mut chosen_vis = 0u32;
        let mut chosen_depth = 24u8;
        let mut argb_vis = None;

        for s_idx in 0..num_roots {
            if off + 40 > body.len() {
                break;
            }
            let root = get_u32(&body, off);
            let cmap = get_u32(&body, off + 4);
            let sw = get_u16(&body, off + 20);
            let sh = get_u16(&body, off + 22);
            let rvis = get_u32(&body, off + 32);
            let rdepth = body[off + 38];
            let n_depths = body[off + 39] as usize;
            let mut doff = off + 40;
            let mut found_argb = None;
            for _ in 0..n_depths {
                if doff + 8 > body.len() {
                    break;
                }
                let depth = body[doff];
                let n_vis = get_u16(&body, doff + 2) as usize;
                doff += 8;
                for _ in 0..n_vis {
                    if doff + 24 > body.len() {
                        break;
                    }
                    let vid = get_u32(&body, doff);
                    let class = body[doff + 4];
                    let r_mask = get_u32(&body, doff + 8);
                    if depth == 32 && class == 4 && r_mask == 0x00FF_0000 && found_argb.is_none() {
                        found_argb = Some(vid);
                    }
                    doff += 24;
                }
            }
            if s_idx == screen_idx || chosen_root == 0 {
                chosen_root = root;
                chosen_cmap = cmap;
                chosen_w = sw;
                chosen_h = sh;
                chosen_vis = rvis;
                chosen_depth = rdepth;
                argb_vis = found_argb;
            }
            off = doff;
        }

        let mut conn = Self {
            stream,
            seq: 0,
            xid_base,
            xid_mask,
            xid_next: 1,
            max_req_bytes,
            root: chosen_root,
            root_visual: chosen_vis,
            root_depth: chosen_depth,
            default_colormap: chosen_cmap,
            screen_w: chosen_w,
            screen_h: chosen_h,
            argb_visual: argb_vis,
            argb_colormap: None,
            argb_depth: if argb_vis.is_some() { 32 } else { chosen_depth },
            shape_opcode: None,
            xfixes_opcode: None,
            xi_opcode: None,
            wm_protocols: 0,
            wm_delete_window: 0,
            xdnd_selection: 0,
            utf8_string: 0,
            net_wm_name: 0,
            net_wm_icon: 0,
            net_active_window: 0,
            net_wm_state: 0,
            net_wm_state_fullscreen: 0,
            vol_up_kc: 123,
            vol_down_kc: 122,
            vol_mute_kc: 121,
            cursor_hidden: false,
            events: VecDeque::new(),
        };

        if let Some(avis) = conn.argb_visual {
            let cmap = conn.alloc_id();
            conn.create_colormap(cmap, conn.root, avis)?;
            conn.argb_colormap = Some(cmap);
        }

        conn.wm_protocols = conn.intern_atom("WM_PROTOCOLS", false)?;
        conn.wm_delete_window = conn.intern_atom("WM_DELETE_WINDOW", false)?;
        conn.xdnd_selection = conn.intern_atom("XdndSelection", false)?;
        conn.utf8_string = conn.intern_atom("UTF8_STRING", false)?;
        conn.net_wm_name = conn.intern_atom("_NET_WM_NAME", false)?;
        conn.net_wm_icon = conn.intern_atom("_NET_WM_ICON", false)?;
        conn.net_active_window = conn.intern_atom("_NET_ACTIVE_WINDOW", false)?;
        conn.net_wm_state = conn.intern_atom("_NET_WM_STATE", false)?;
        conn.net_wm_state_fullscreen = conn.intern_atom("_NET_WM_STATE_FULLSCREEN", false)?;

        conn.shape_opcode = conn.query_extension("SHAPE")?;
        if let Some(xf) = conn.query_extension("XFIXES")? {
            if conn.xfixes_query_version(xf).is_ok() {
                conn.xfixes_opcode = Some(xf);
            }
        }
        if let Some(xi) = conn.query_extension("XInputExtension")? {
            if conn.xi_query_version(xi).is_ok() && conn.xi_select_raw_events(xi, conn.root).is_ok() {
                conn.xi_opcode = Some(xi);
            }
        }
        conn.query_volume_keycodes();
        Ok(conn)
    }

    fn query_volume_keycodes(&mut self) {
        let mut b = Vec::with_capacity(8);
        b.push(101); // GetKeyboardMapping
        b.push(0);
        push_u16(&mut b, 2);
        b.push(8);
        b.push(240);
        push_u16(&mut b, 0);
        let Ok(seq) = self.send(&b) else { return };
        let Ok(r) = self.wait_reply(seq) else { return };
        let syms_per_kc = r.get(1).copied().unwrap_or(0) as usize;
        if syms_per_kc == 0 || r.len() < 32 {
            return;
        }
        let body = &r[32..];
        let kc_count = body.len() / (syms_per_kc * 4);
        for i in 0..kc_count {
            let kc = (8 + i) as u8;
            for j in 0..syms_per_kc.min(4) {
                let sym = get_u32(body, (i * syms_per_kc + j) * 4);
                match sym {
                    0x1008_FF13 => self.vol_up_kc = kc,   // XF86AudioRaiseVolume
                    0x1008_FF11 => self.vol_down_kc = kc, // XF86AudioLowerVolume
                    0x1008_FF12 => self.vol_mute_kc = kc, // XF86AudioMute
                    _ => {}
                }
            }
        }
    }

    pub fn has_xi2(&self) -> bool {
        self.xi_opcode.is_some()
    }

    pub fn alloc_id(&mut self) -> Xid {
        let shift = self.xid_mask.trailing_zeros();
        let id = self.xid_base | ((self.xid_next << shift) & self.xid_mask);
        self.xid_next = self.xid_next.wrapping_add(1).max(1);
        id
    }

    fn send(&mut self, bytes: &[u8]) -> io::Result<u16> {
        self.seq = self.seq.wrapping_add(1);
        self.stream.write_all(bytes)?;
        Ok(self.seq)
    }

    fn parse_packet(&mut self, pkt: &[u8; 32]) -> io::Result<Option<(bool, u16, Vec<u8>)>> {
        let code = pkt[0];
        if code == 1 {
            let seq = get_u16(pkt, 2);
            let extra = get_u32(pkt, 4) as usize * 4;
            let mut full = Vec::with_capacity(32 + extra);
            full.extend_from_slice(pkt);
            if extra > 0 {
                full.resize(32 + extra, 0);
                self.stream.read_exact(&mut full[32..])?;
            }
            return Ok(Some((true, seq, full)));
        }
        if code == 0 {
            let seq = get_u16(pkt, 2);
            return Ok(Some((false, seq, pkt.to_vec())));
        }
        let ev = code & 0x7F;
        if ev == 35 {
            let ext = pkt[1];
            let extra = get_u32(pkt, 4) as usize * 4;
            let mut full = vec![0u8; 32 + extra];
            full[..32].copy_from_slice(pkt);
            if extra > 0 {
                self.stream.read_exact(&mut full[32..])?;
            }
            if Some(ext) == self.xi_opcode {
                let evtype = get_u16(&full, 8);
                let detail = get_u32(&full, 16);
                match evtype {
                    13 => {
                        let kc = detail as u8;
                        if kc == self.vol_up_kc {
                            self.events.push_back(XEvent::RawVolumeKey(1.0));
                        } else if kc == self.vol_down_kc || kc == self.vol_mute_kc {
                            self.events.push_back(XEvent::RawVolumeKey(0.0));
                        }
                    }
                    15 => self.events.push_back(XEvent::RawButtonPress { detail }),
                    16 => self.events.push_back(XEvent::RawButtonRelease { detail }),
                    17 => self.events.push_back(XEvent::RawMotion),
                    _ => {}
                }
            }
            return Ok(None);
        }
        match ev {
            4 => self.events.push_back(XEvent::ButtonPress {
                button: pkt[1],
                time: get_u32(pkt, 4),
                win: get_u32(pkt, 12),
                x: get_i16(pkt, 24),
                y: get_i16(pkt, 26),
                state: get_u16(pkt, 28),
            }),
            5 => self.events.push_back(XEvent::ButtonRelease {
                button: pkt[1],
                time: get_u32(pkt, 4),
                win: get_u32(pkt, 12),
                x: get_i16(pkt, 24),
                y: get_i16(pkt, 26),
                state: get_u16(pkt, 28),
            }),
            6 => self.events.push_back(XEvent::MotionNotify {
                win: get_u32(pkt, 12),
                x: get_i16(pkt, 24),
                y: get_i16(pkt, 26),
            }),
            8 => self.events.push_back(XEvent::LeaveNotify { win: get_u32(pkt, 12) }),
            12 => self.events.push_back(XEvent::Expose { win: get_u32(pkt, 4) }),
            22 => self.events.push_back(XEvent::ConfigureNotify {
                win: get_u32(pkt, 8),
                x: get_i16(pkt, 16) as i32,
                y: get_i16(pkt, 18) as i32,
                w: get_u16(pkt, 20),
                h: get_u16(pkt, 22),
            }),
            33 => {
                let win = get_u32(pkt, 4);
                let ty = get_u32(pkt, 8);
                let d0 = get_u32(pkt, 12);
                if ty == self.wm_protocols && d0 == self.wm_delete_window {
                    self.events.push_back(XEvent::DeleteWindow { win });
                }
            }
            _ => {}
        }
        Ok(None)
    }

    fn wait_reply(&mut self, target_seq: u16) -> io::Result<Vec<u8>> {
        let mut pkt = [0u8; 32];
        loop {
            self.stream.read_exact(&mut pkt)?;
            if let Some((ok, seq, data)) = self.parse_packet(&pkt)? {
                if seq == target_seq {
                    if ok {
                        return Ok(data);
                    }
                    return Err(io::Error::new(
                        io::ErrorKind::Other,
                        format!("X11 error code={} seq={seq}", data[1]),
                    ));
                }
            }
        }
    }

    pub fn poll_event(&mut self) -> Option<XEvent> {
        if self.events.is_empty() {
            let _ = self.stream.set_nonblocking(true);
            loop {
                let mut pkt = [0u8; 32];
                match self.stream.read_exact(&mut pkt) {
                    Ok(()) => {
                        let _ = self.stream.set_nonblocking(false);
                        let _ = self.parse_packet(&pkt);
                        let _ = self.stream.set_nonblocking(true);
                    }
                    Err(_) => break,
                }
            }
            let _ = self.stream.set_nonblocking(false);
        }
        self.events.pop_front()
    }

    fn intern_atom(&mut self, name: &str, only_if_exists: bool) -> io::Result<Xid> {
        let pad = pad4(name.len());
        let len_words = (8 + name.len() + pad) / 4;
        let mut b = Vec::with_capacity(len_words * 4);
        b.push(16);
        b.push(u8::from(only_if_exists));
        push_u16(&mut b, len_words as u16);
        push_u16(&mut b, name.len() as u16);
        push_u16(&mut b, 0);
        b.extend_from_slice(name.as_bytes());
        b.resize(b.len() + pad, 0);
        let seq = self.send(&b)?;
        let r = self.wait_reply(seq)?;
        Ok(get_u32(&r, 8))
    }

    fn query_extension(&mut self, name: &str) -> io::Result<Option<u8>> {
        let pad = pad4(name.len());
        let len_words = (8 + name.len() + pad) / 4;
        let mut b = Vec::with_capacity(len_words * 4);
        b.push(98);
        b.push(0);
        push_u16(&mut b, len_words as u16);
        push_u16(&mut b, name.len() as u16);
        push_u16(&mut b, 0);
        b.extend_from_slice(name.as_bytes());
        b.resize(b.len() + pad, 0);
        let seq = self.send(&b)?;
        let r = self.wait_reply(seq)?;
        Ok(if r[8] != 0 { Some(r[9]) } else { None })
    }

    fn xfixes_query_version(&mut self, op: u8) -> io::Result<()> {
        let mut b = Vec::with_capacity(12);
        b.push(op);
        b.push(0);
        push_u16(&mut b, 3);
        push_u32(&mut b, 4);
        push_u32(&mut b, 0);
        let seq = self.send(&b)?;
        let _ = self.wait_reply(seq)?;
        Ok(())
    }

    fn xi_query_version(&mut self, op: u8) -> io::Result<()> {
        let mut b = Vec::with_capacity(8);
        b.push(op);
        b.push(47);
        push_u16(&mut b, 2);
        push_u16(&mut b, 2);
        push_u16(&mut b, 0);
        let seq = self.send(&b)?;
        let _ = self.wait_reply(seq)?;
        Ok(())
    }

    fn xi_select_raw_events(&mut self, op: u8, win: Xid) -> io::Result<()> {
        let mut b = Vec::with_capacity(20);
        b.push(op);
        b.push(46);
        push_u16(&mut b, 5);
        push_u32(&mut b, win);
        push_u16(&mut b, 1);
        push_u16(&mut b, 0);
        push_u16(&mut b, 1); // XIAllMasterDevices
        push_u16(&mut b, 1); // 1 u32 mask
        push_u32(&mut b, (1 << 13) | (1 << 15) | (1 << 16) | (1 << 17));
        self.send(&b)?;
        Ok(())
    }

    fn create_colormap(&mut self, mid: Xid, win: Xid, visual: u32) -> io::Result<()> {
        let mut b = Vec::with_capacity(16);
        b.push(78);
        b.push(0); // AllocNone
        push_u16(&mut b, 4);
        push_u32(&mut b, mid);
        push_u32(&mut b, win);
        push_u32(&mut b, visual);
        self.send(&b)?;
        Ok(())
    }

    pub fn create_argb_overlay(&mut self, x: i16, y: i16, w: u16, h: u16) -> io::Result<(Xid, Xid, u8)> {
        let wid = self.alloc_id();
        let depth = self.argb_depth;
        let visual = self.argb_visual.unwrap_or(0);
        let cmap = self.argb_colormap.unwrap_or(self.default_colormap);
        // BackPixel(0x2) | BorderPixel(0x8) | OverrideRedirect(0x200) | Colormap(0x2000)
        let mask: u32 = 0x0000_220A;
        let mut b = Vec::with_capacity(48);
        b.push(1);
        b.push(depth);
        push_u16(&mut b, 12);
        push_u32(&mut b, wid);
        push_u32(&mut b, self.root);
        push_i16(&mut b, x);
        push_i16(&mut b, y);
        push_u16(&mut b, w);
        push_u16(&mut b, h);
        push_u16(&mut b, 0);
        push_u16(&mut b, 1); // InputOutput
        push_u32(&mut b, visual);
        push_u32(&mut b, mask);
        push_u32(&mut b, 0); // BackPixel
        push_u32(&mut b, 0); // BorderPixel
        push_u32(&mut b, 1); // OverrideRedirect
        push_u32(&mut b, cmap);
        self.send(&b)?;

        let gcid = self.alloc_id();
        self.create_gc(gcid, wid)?;
        Ok((wid, gcid, depth))
    }

    pub fn create_studio_window(&mut self, x: i16, y: i16, w: u16, h: u16, title: &str, icon_argb: &[u32; 32 * 32]) -> io::Result<(Xid, Xid, u8)> {
        let wid = self.alloc_id();
        // BackPixel(0x2) | EventMask(0x800)
        let mask: u32 = 0x0000_0802;
        let ev_mask: u32 = 0x0000_0004 // ButtonPress
            | 0x0000_0008 // ButtonRelease
            | 0x0000_0020 // LeaveWindow
            | 0x0000_0040 // PointerMotion
            | 0x0000_8000 // Exposure
            | 0x0002_0000; // StructureNotify
        let mut b = Vec::with_capacity(40);
        b.push(1);
        b.push(self.root_depth);
        push_u16(&mut b, 10);
        push_u32(&mut b, wid);
        push_u32(&mut b, self.root);
        push_i16(&mut b, x);
        push_i16(&mut b, y);
        push_u16(&mut b, w);
        push_u16(&mut b, h);
        push_u16(&mut b, 0);
        push_u16(&mut b, 1); // InputOutput
        push_u32(&mut b, 0); // CopyFromParent
        push_u32(&mut b, mask);
        push_u32(&mut b, 0x00EAEAE5);
        push_u32(&mut b, ev_mask);
        self.send(&b)?;

        let gcid = self.alloc_id();
        self.create_gc(gcid, wid)?;

        self.change_property_u8(wid, 39, 31, title.as_bytes())?; // WM_NAME, STRING
        self.change_property_u8(wid, self.net_wm_name, self.utf8_string, title.as_bytes())?;
        self.change_property_u8(wid, 67, 31, b"pet-cursor\0Pet cursor\0")?; // WM_CLASS
        let del = [self.wm_delete_window];
        self.change_property_u32(wid, self.wm_protocols, 4, &del)?; // ATOM

        let mut icon = Vec::with_capacity(2 + 32 * 32);
        icon.push(32);
        icon.push(32);
        icon.extend_from_slice(icon_argb);
        self.change_property_u32(wid, self.net_wm_icon, 6, &icon)?; // CARDINAL

        Ok((wid, gcid, self.root_depth))
    }

    fn create_gc(&mut self, cid: Xid, drawable: Xid) -> io::Result<()> {
        let mut b = Vec::with_capacity(16);
        b.push(55);
        b.push(0);
        push_u16(&mut b, 4);
        push_u32(&mut b, cid);
        push_u32(&mut b, drawable);
        push_u32(&mut b, 0);
        self.send(&b)?;
        Ok(())
    }

    fn change_property_u8(&mut self, win: Xid, prop: Xid, ty: Xid, data: &[u8]) -> io::Result<()> {
        let pad = pad4(data.len());
        let len_words = (24 + data.len() + pad) / 4;
        let mut b = Vec::with_capacity(len_words * 4);
        b.push(18);
        b.push(0); // Replace
        push_u16(&mut b, len_words as u16);
        push_u32(&mut b, win);
        push_u32(&mut b, prop);
        push_u32(&mut b, ty);
        b.push(8);
        b.extend_from_slice(&[0; 3]);
        push_u32(&mut b, data.len() as u32);
        b.extend_from_slice(data);
        b.resize(b.len() + pad, 0);
        self.send(&b)?;
        Ok(())
    }

    fn change_property_u32(&mut self, win: Xid, prop: Xid, ty: Xid, data: &[u32]) -> io::Result<()> {
        let len_words = 6 + data.len();
        let mut b = Vec::with_capacity(len_words * 4);
        b.push(18);
        b.push(0); // Replace
        push_u16(&mut b, len_words as u16);
        push_u32(&mut b, win);
        push_u32(&mut b, prop);
        push_u32(&mut b, ty);
        b.push(32);
        b.extend_from_slice(&[0; 3]);
        push_u32(&mut b, data.len() as u32);
        for &v in data {
            push_u32(&mut b, v);
        }
        self.send(&b)?;
        Ok(())
    }

    pub fn map_window(&mut self, win: Xid) -> io::Result<()> {
        let mut b = Vec::with_capacity(8);
        b.push(8);
        b.push(0);
        push_u16(&mut b, 2);
        push_u32(&mut b, win);
        self.send(&b)?;
        Ok(())
    }

    pub fn unmap_window(&mut self, win: Xid) -> io::Result<()> {
        let mut b = Vec::with_capacity(8);
        b.push(10);
        b.push(0);
        push_u16(&mut b, 2);
        push_u32(&mut b, win);
        self.send(&b)?;
        Ok(())
    }

    pub fn configure_pos_above(&mut self, win: Xid, x: i32, y: i32, raise: bool) -> io::Result<()> {
        let mask: u16 = if raise { 0x0043 } else { 0x0003 };
        let len_words = if raise { 6 } else { 5 };
        let mut b = Vec::with_capacity(len_words * 4);
        b.push(12);
        b.push(0);
        push_u16(&mut b, len_words as u16);
        push_u32(&mut b, win);
        push_u16(&mut b, mask);
        push_u16(&mut b, 0);
        push_u32(&mut b, x as u32);
        push_u32(&mut b, y as u32);
        if raise {
            push_u32(&mut b, 0); // StackMode::Above
        }
        self.send(&b)?;
        Ok(())
    }

    pub fn set_input_passthrough(&mut self, win: Xid, passthrough: bool, w: u16, h: u16) -> io::Result<()> {
        if passthrough {
            self.set_input_rect(win, 0, 0, 0, 0)
        } else {
            self.set_input_rect(win, 0, 0, w, h)
        }
    }

    pub fn set_input_rect(&mut self, win: Xid, rx: i16, ry: i16, rw: u16, rh: u16) -> io::Result<()> {
        let Some(op) = self.shape_opcode else {
            return Ok(());
        };
        let has_rect = rw > 0 && rh > 0;
        let len_words = 4 + usize::from(has_rect) * 2;
        let mut b = Vec::with_capacity(len_words * 4);
        b.push(op);
        b.push(1); // X_ShapeRectangles
        push_u16(&mut b, len_words as u16);
        b.push(0); // ShapeSet
        b.push(2); // ShapeInput
        b.push(0); // UnSorted
        b.push(0);
        push_u32(&mut b, win);
        push_i16(&mut b, 0);
        push_i16(&mut b, 0);
        if has_rect {
            push_i16(&mut b, rx);
            push_i16(&mut b, ry);
            push_u16(&mut b, rw);
            push_u16(&mut b, rh);
        }
        self.send(&b)?;
        Ok(())
    }

    pub fn set_cursor_hidden(&mut self, hide: bool) -> io::Result<()> {
        let Some(op) = self.xfixes_opcode else {
            return Ok(());
        };
        if hide == self.cursor_hidden {
            return Ok(());
        }
        let mut b = Vec::with_capacity(8);
        b.push(op);
        b.push(if hide { 29 } else { 30 });
        push_u16(&mut b, 2);
        push_u32(&mut b, self.root);
        self.send(&b)?;
        self.cursor_hidden = hide;
        Ok(())
    }

    pub fn put_image_bgra(&mut self, drawable: Xid, gc: Xid, depth: u8, w: usize, h: usize, buf: &[u8]) -> io::Result<()> {
        self.put_image_subrect_bgra(drawable, gc, depth, w, h, 0, 0, w, h, buf)
    }

    pub fn put_image_subrect_bgra(
        &mut self,
        drawable: Xid,
        gc: Xid,
        depth: u8,
        buf_w: usize,
        buf_h: usize,
        rx: usize,
        ry: usize,
        rw: usize,
        rh: usize,
        buf: &[u8],
    ) -> io::Result<()> {
        if rw == 0 || rh == 0 || rx + rw > buf_w || ry + rh > buf_h || buf.len() < buf_w * buf_h * 4 {
            return Ok(());
        }
        let max_payload = self.max_req_bytes.saturating_sub(32).min(65500);
        let row_bytes = rw * 4;
        let rows_per_chunk = (max_payload / row_bytes).max(1);
        let mut stripe = Vec::new();
        let mut y = 0usize;
        while y < rh {
            let ch = (rh - y).min(rows_per_chunk);
            stripe.clear();
            if rx == 0 && rw == buf_w {
                let off = (ry + y) * buf_w * 4;
                stripe.extend_from_slice(&buf[off..off + ch * row_bytes]);
            } else {
                stripe.reserve(ch * row_bytes);
                for row in 0..ch {
                    let off = ((ry + y + row) * buf_w + rx) * 4;
                    stripe.extend_from_slice(&buf[off..off + row_bytes]);
                }
            }
            let len_words = 6 + stripe.len() / 4;
            let mut b = Vec::with_capacity(24 + stripe.len());
            b.push(72); // PutImage
            b.push(2); // ZPixmap
            push_u16(&mut b, len_words as u16);
            push_u32(&mut b, drawable);
            push_u32(&mut b, gc);
            push_u16(&mut b, rw as u16);
            push_u16(&mut b, ch as u16);
            push_i16(&mut b, rx as i16);
            push_i16(&mut b, (ry + y) as i16);
            b.push(0);
            b.push(depth);
            push_u16(&mut b, 0);
            b.extend_from_slice(&stripe);
            self.send(&b)?;
            y += ch;
        }
        Ok(())
    }

    pub fn query_pointer(&mut self, win: Xid) -> io::Result<(i16, i16, i16, i16, u16)> {
        let mut b = Vec::with_capacity(8);
        b.push(38);
        b.push(0);
        push_u16(&mut b, 2);
        push_u32(&mut b, win);
        let seq = self.send(&b)?;
        let r = self.wait_reply(seq)?;
        Ok((
            get_i16(&r, 16),
            get_i16(&r, 18),
            get_i16(&r, 20),
            get_i16(&r, 22),
            get_u16(&r, 24),
        ))
    }

    pub fn has_xdnd_drag(&mut self) -> bool {
        let mut b = Vec::with_capacity(8);
        b.push(23); // GetSelectionOwner
        b.push(0);
        push_u16(&mut b, 2);
        push_u32(&mut b, self.xdnd_selection);
        let Ok(seq) = self.send(&b) else { return false };
        self.wait_reply(seq).map_or(false, |r| get_u32(&r, 8) != 0)
    }

    pub fn get_property(&mut self, win: Xid, prop: Xid, max_words: u32) -> io::Result<(Xid, u8, Vec<u8>)> {
        let mut b = Vec::with_capacity(24);
        b.push(20); // GetProperty
        b.push(0);
        push_u16(&mut b, 6);
        push_u32(&mut b, win);
        push_u32(&mut b, prop);
        push_u32(&mut b, 0); // AnyPropertyType
        push_u32(&mut b, 0);
        push_u32(&mut b, max_words);
        let seq = self.send(&b)?;
        let r = self.wait_reply(seq)?;
        let format = r[1];
        let ty = get_u32(&r, 8);
        let nitems = get_u32(&r, 16) as usize;
        let byte_len = match format {
            8 => nitems,
            16 => nitems * 2,
            32 => nitems * 4,
            _ => 0,
        };
        let end = (32 + byte_len).min(r.len());
        Ok((ty, format, r[32..end].to_vec()))
    }

    pub fn get_geometry(&mut self, win: Xid) -> io::Result<(i16, i16, u16, u16)> {
        let mut b = Vec::with_capacity(8);
        b.push(14); // GetGeometry
        b.push(0);
        push_u16(&mut b, 2);
        push_u32(&mut b, win);
        let seq = self.send(&b)?;
        let r = self.wait_reply(seq)?;
        Ok((get_i16(&r, 12), get_i16(&r, 14), get_u16(&r, 16), get_u16(&r, 18)))
    }

    pub fn xfixes_cursor_is_blank(&mut self) -> bool {
        let Some(op) = self.xfixes_opcode else {
            return false;
        };
        let mut b = Vec::with_capacity(4);
        b.push(op);
        b.push(4); // XFixesGetCursorImage
        push_u16(&mut b, 1);
        let Ok(seq) = self.send(&b) else { return false };
        let Ok(r) = self.wait_reply(seq) else { return false };
        if r.len() < 32 {
            return false;
        }
        let w = get_u16(&r, 12) as usize;
        let h = get_u16(&r, 14) as usize;
        if w == 0 || h == 0 || r.len() < 32 + w * h * 4 {
            return false;
        }
        !r[32..32 + w * h * 4]
            .chunks_exact(4)
            .any(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]]) >> 24 > 6)
    }

    pub fn is_studio_foreground(&mut self, studio_win: Xid) -> bool {
        let Ok((_, fmt, data)) = self.get_property(self.root, self.net_active_window, 1) else {
            return false;
        };
        fmt == 32 && data.len() >= 4 && get_u32(&data, 0) == studio_win
    }

    pub fn active_window_class_and_title(&mut self, studio_win: Xid) -> (bool, String, String) {
        let Ok((_, fmt, data)) = self.get_property(self.root, self.net_active_window, 1) else {
            return (false, String::new(), String::new());
        };
        if fmt != 32 || data.len() < 4 {
            return (false, String::new(), String::new());
        }
        let active = get_u32(&data, 0);
        if active == 0 || active == studio_win {
            return (false, String::new(), String::new());
        }
        let mut is_fs = false;
        if let Ok((_, sfmt, sdata)) = self.get_property(active, self.net_wm_state, 16) {
            if sfmt == 32 {
                for ch in sdata.chunks_exact(4) {
                    if get_u32(ch, 0) == self.net_wm_state_fullscreen {
                        is_fs = true;
                        break;
                    }
                }
            }
        }
        if !is_fs {
            if let Ok((_, _, w, h)) = self.get_geometry(active) {
                if w >= self.screen_w.saturating_sub(4) && h >= self.screen_h.saturating_sub(40) {
                    is_fs = true;
                }
            }
        }
        let title = self
            .get_property(active, self.net_wm_name, 128)
            .ok()
            .filter(|(_, f, d)| *f == 8 && !d.is_empty())
            .or_else(|| self.get_property(active, 39, 128).ok())
            .map(|(_, _, d)| String::from_utf8_lossy(&d).to_ascii_lowercase())
            .unwrap_or_default();
        // XA_WM_CLASS = 67 (predefined atom)
        let wm_class = self
            .get_property(active, 67, 64)
            .ok()
            .map(|(_, _, d)| {
                String::from_utf8_lossy(&d)
                    .replace('\0', " ")
                    .to_ascii_lowercase()
            })
            .unwrap_or_default();
        (is_fs, wm_class, title)
    }

    pub fn destroy_window(&mut self, win: Xid) {
        let mut b = Vec::with_capacity(8);
        b.push(4);
        b.push(0);
        push_u16(&mut b, 2);
        push_u32(&mut b, win);
        let _ = self.send(&b);
    }
}

impl Drop for DisplayConn {
    fn drop(&mut self) {
        let _ = self.set_cursor_hidden(false);
    }
}
