use std::ffi::c_void;
use std::ptr::null_mut;
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::macos::objc::{
    cls, msg0, msg1, msg2, msg3, msg4, ns_string, CGRect, CGSize, Id, MTLCreateSystemDefaultDevice,
    NIL, NO, YES,
};
use crate::rig::{GpuDecalSeg, GpuEllipsoid, GpuFrame, MAX_DECALS, MAX_ELLIPSOIDS};
use crate::yarn::GpuYarnUniforms;

const METALLIB_BYTES: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/pet.metallib"));

const MTL_PIXEL_FORMAT_BGRA8_UNORM: usize = 80;
const MTL_RESOURCE_STORAGE_MODE_SHARED: usize = 0;
const MTL_LOAD_ACTION_CLEAR: usize = 2;
const MTL_STORE_ACTION_STORE: usize = 1;
const MTL_PRIMITIVE_TRIANGLE_STRIP: usize = 4;

const RING_SLOTS: usize = 32;
const ELL_SLOT_BYTES: usize = ((std::mem::size_of::<GpuEllipsoid>() * MAX_ELLIPSOIDS) + 255) & !255;
const DEC_SLOT_BYTES: usize = ((std::mem::size_of::<GpuDecalSeg>() * MAX_DECALS) + 255) & !255;

#[repr(C)]
struct MTLClearColor {
    red: f64,
    green: f64,
    blue: f64,
    alpha: f64,
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GpuRect {
    pub rect: [f32; 4], // x0, y0, x1, y1 in points
    pub vp: [f32; 4],   // vp_w, vp_h, 0, 0
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GpuDotUniforms {
    pub geom: [f32; 4], // cx, cy, radius, border
    pub opts: [f32; 4], // alpha, press_scale, shadow_a, 0
}

pub fn pet_tight_rect(frame: &GpuFrame, vp_w: f32, vp_h: f32) -> [f32; 4] {
    let u = &frame.uniforms;
    let pad = 8.0 * u.scale.max(0.5);
    let x0 = (u.anchor_x + u.bbox[0] * u.scale - pad).floor().max(0.0);
    let y0 = (u.anchor_y + u.bbox[1] * u.scale - pad).floor().max(0.0);
    let x1 = (u.anchor_x + u.bbox[2] * u.scale + pad).ceil().min(vp_w);
    let y1 = (u.anchor_y + u.bbox[3] * u.scale + pad).ceil().min(vp_h);
    [x0, y0, x1.max(x0), y1.max(y0)]
}

pub fn yarn_tight_rect(y: &GpuYarnUniforms, vp_w: f32, vp_h: f32) -> [f32; 4] {
    let mut x0 = y.center_x - y.radius * 2.2;
    let mut x1 = y.center_x + y.radius * 2.2;
    let mut y0 = y.center_y - y.radius * 2.2;
    let mut y1 = y.center_y + y.radius * 2.2;
    let n = (y.tail_count as usize).min(15);
    for pt in &y.tail_pts[..n] {
        x0 = x0.min(pt[0] - 12.0);
        x1 = x1.max(pt[0] + 12.0);
        y0 = y0.min(pt[1] - 12.0);
        y1 = y1.max(pt[1] + 12.0);
    }
    [
        x0.floor().max(0.0),
        y0.floor().max(0.0),
        x1.ceil().min(vp_w).max(x0),
        y1.ceil().min(vp_h).max(y0),
    ]
}

pub fn dot_tight_rect(d: &GpuDotUniforms, vp_w: f32, vp_h: f32) -> [f32; 4] {
    let r = d.geom[2] * d.opts[1] + d.geom[3] + 6.0;
    let x0 = (d.geom[0] - r).floor().max(0.0);
    let y0 = (d.geom[1] - r).floor().max(0.0);
    let x1 = (d.geom[0] + r).ceil().min(vp_w);
    let y1 = (d.geom[1] + r).ceil().min(vp_h);
    [x0, y0, x1.max(x0), y1.max(y0)]
}

pub struct MetalContext {
    pub device: Id,
    pub queue: Id,
    pub pet_pso: Id,
    pub yarn_pso: Id,
    pub dot_pso: Id,
    rpd: Id,
    att0: Id,
    pet_ell_buf: Id,
    pet_dec_buf: Id,
    slot_cursor: AtomicUsize,
}

pub struct MetalSurface {
    pub layer: Id,
    pub width_pt: f64,
    pub height_pt: f64,
    pub scale: f64,
    pub presents_with_tx: bool,
}

impl MetalContext {
    pub fn new() -> Result<Self, &'static str> {
        unsafe {
            let device = MTLCreateSystemDefaultDevice();
            if device.is_null() {
                return Err("Metal GPU device unavailable");
            }
            let queue: Id = msg0(device, c"newCommandQueue");
            if queue.is_null() {
                return Err("Failed to create MTLCommandQueue");
            }

            let disp = crate::macos::objc::dispatch_data_create(
                METALLIB_BYTES.as_ptr() as *const c_void,
                METALLIB_BYTES.len(),
                null_mut(),
                null_mut(),
            );
            let mut err: Id = NIL;
            let library: Id = msg2(device, c"newLibraryWithData:error:", disp, &mut err as *mut Id);
            crate::macos::objc::dispatch_release(disp);
            if library.is_null() {
                return Err("Failed to load precompiled pet.metallib");
            }

            let vs_fn: Id = msg1(library, c"newFunctionWithName:", ns_string("vs_rect"));
            let pet_fs: Id = msg1(library, c"newFunctionWithName:", ns_string("fs_pet"));
            let yarn_fs: Id = msg1(library, c"newFunctionWithName:", ns_string("fs_yarn"));
            let dot_fs: Id = msg1(library, c"newFunctionWithName:", ns_string("fs_dot"));

            let pet_pso = Self::build_pso(device, vs_fn, pet_fs)?;
            let yarn_pso = Self::build_pso(device, vs_fn, yarn_fs)?;
            let dot_pso = Self::build_pso(device, vs_fn, dot_fs)?;

            let _: () = msg0(vs_fn, c"release");
            let _: () = msg0(pet_fs, c"release");
            let _: () = msg0(yarn_fs, c"release");
            let _: () = msg0(dot_fs, c"release");
            let _: () = msg0(library, c"release");

            let pet_ell_buf = Self::new_shared_buf(device, ELL_SLOT_BYTES * RING_SLOTS);
            let pet_dec_buf = Self::new_shared_buf(device, DEC_SLOT_BYTES * RING_SLOTS);

            let rpd: Id = msg0(cls(c"MTLRenderPassDescriptor"), c"new");
            let atts: Id = msg0(rpd, c"colorAttachments");
            let att0: Id = msg1(atts, c"objectAtIndexedSubscript:", 0usize);
            let _: () = msg1(att0, c"setLoadAction:", MTL_LOAD_ACTION_CLEAR);
            let _: () = msg1(att0, c"setStoreAction:", MTL_STORE_ACTION_STORE);
            let _: () = msg1(
                att0,
                c"setClearColor:",
                MTLClearColor { red: 0.0, green: 0.0, blue: 0.0, alpha: 0.0 },
            );

            Ok(Self {
                device,
                queue,
                pet_pso,
                yarn_pso,
                dot_pso,
                rpd,
                att0,
                pet_ell_buf,
                pet_dec_buf,
                slot_cursor: AtomicUsize::new(0),
            })
        }
    }

    unsafe fn new_shared_buf(device: Id, len: usize) -> Id {
        msg2(device, c"newBufferWithLength:options:", len, MTL_RESOURCE_STORAGE_MODE_SHARED)
    }

    unsafe fn build_pso(device: Id, vs: Id, fs: Id) -> Result<Id, &'static str> {
        let desc: Id = msg0(cls(c"MTLRenderPipelineDescriptor"), c"new");
        let _: () = msg1(desc, c"setVertexFunction:", vs);
        let _: () = msg1(desc, c"setFragmentFunction:", fs);
        let attachments: Id = msg0(desc, c"colorAttachments");
        let att0: Id = msg1(attachments, c"objectAtIndexedSubscript:", 0usize);
        let _: () = msg1(att0, c"setPixelFormat:", MTL_PIXEL_FORMAT_BGRA8_UNORM);
        let _: () = msg1(att0, c"setBlendingEnabled:", YES);
        // Premultiplied alpha blending (RGB already * A in shader)
        let _: () = msg1(att0, c"setSourceRGBBlendFactor:", 1usize);
        let _: () = msg1(att0, c"setDestinationRGBBlendFactor:", 5usize);
        let _: () = msg1(att0, c"setSourceAlphaBlendFactor:", 1usize);
        let _: () = msg1(att0, c"setDestinationAlphaBlendFactor:", 5usize);

        let mut err: Id = NIL;
        let pso: Id = msg2(
            device,
            c"newRenderPipelineStateWithDescriptor:error:",
            desc,
            &mut err as *mut Id,
        );
        let _: () = msg0(desc, c"release");
        if pso.is_null() {
            return Err("Failed to create MTLRenderPipelineState");
        }
        Ok(pso)
    }

    pub fn create_surface(&self, view: Id, w_pt: f64, h_pt: f64, scale: f64) -> MetalSurface {
        self.create_surface_with_tx(view, w_pt, h_pt, scale, false)
    }

    pub fn create_surface_with_tx(
        &self,
        view: Id,
        w_pt: f64,
        h_pt: f64,
        scale: f64,
        presents_with_tx: bool,
    ) -> MetalSurface {
        unsafe {
            let layer: Id = msg0(cls(c"CAMetalLayer"), c"layer");
            let _: () = msg1(layer, c"setDevice:", self.device);
            let _: () = msg1(layer, c"setPixelFormat:", MTL_PIXEL_FORMAT_BGRA8_UNORM);
            let _: () = msg1(layer, c"setOpaque:", NO);
            let _: () = msg1(layer, c"setFramebufferOnly:", YES);
            let _: () = msg1(layer, c"setPresentsWithTransaction:", if presents_with_tx { YES } else { NO });
            let _: () = msg1(layer, c"setMaximumDrawableCount:", 2usize);
            let _: () = msg1(layer, c"setContentsScale:", scale);
            let _: () = msg1(layer, c"setFrame:", CGRect::new(0.0, 0.0, w_pt, h_pt));
            let _: () = msg1(
                layer,
                c"setDrawableSize:",
                CGSize {
                    width: (w_pt * scale).round().max(1.0),
                    height: (h_pt * scale).round().max(1.0),
                },
            );
            let _: () = msg1(view, c"setWantsLayer:", YES);
            let _: () = msg1(view, c"setLayer:", layer);
            MetalSurface {
                layer,
                width_pt: w_pt,
                height_pt: h_pt,
                scale,
                presents_with_tx,
            }
        }
    }

    #[inline]
    unsafe fn set_bytes<T>(enc: Id, sel_name: &std::ffi::CStr, val: &T, idx: usize) {
        let _: () = msg3(
            enc,
            sel_name,
            val as *const T as *const c_void,
            std::mem::size_of::<T>(),
            idx,
        );
    }

    unsafe fn encode_scene_commands(
        &self,
        enc: Id,
        vp_w: f32,
        vp_h: f32,
        yarns: &[(&GpuYarnUniforms, [f32; 4])],
        pets: &[(&GpuFrame, [f32; 4])],
        dot: Option<&GpuDotUniforms>,
    ) {
        let vp = [vp_w, vp_h, 0.0, 0.0];
        if !yarns.is_empty() {
            let _: () = msg1(enc, c"setRenderPipelineState:", self.yarn_pso);
            for &(yu, rect) in yarns {
                if rect[2] - rect[0] < 1.0 || rect[3] - rect[1] < 1.0 {
                    continue;
                }
                let gr = GpuRect { rect, vp };
                Self::set_bytes(enc, c"setVertexBytes:length:atIndex:", &gr, 0);
                Self::set_bytes(enc, c"setFragmentBytes:length:atIndex:", yu, 0);
                let _: () = msg3(
                    enc,
                    c"drawPrimitives:vertexStart:vertexCount:",
                    MTL_PRIMITIVE_TRIANGLE_STRIP,
                    0usize,
                    4usize,
                );
            }
        }

        if !pets.is_empty() {
            let _: () = msg1(enc, c"setRenderPipelineState:", self.pet_pso);
            let ell_base = msg0::<*mut c_void>(self.pet_ell_buf, c"contents") as *mut u8;
            let dec_base = msg0::<*mut c_void>(self.pet_dec_buf, c"contents") as *mut u8;
            for &(frame, rect) in pets {
                if rect[2] - rect[0] < 1.0 || rect[3] - rect[1] < 1.0 {
                    continue;
                }
                let slot = self.slot_cursor.fetch_add(1, Ordering::Relaxed) % RING_SLOTS;
                let e_off = slot * ELL_SLOT_BYTES;
                let d_off = slot * DEC_SLOT_BYTES;
                let e_cnt = (frame.uniforms.count as usize).min(MAX_ELLIPSOIDS);
                if e_cnt > 0 {
                    std::ptr::copy_nonoverlapping(
                        frame.ellipsoids.as_ptr(),
                        ell_base.add(e_off) as *mut GpuEllipsoid,
                        e_cnt,
                    );
                }
                let d_cnt = (frame.uniforms.decal_count as usize).min(MAX_DECALS);
                if d_cnt > 0 {
                    std::ptr::copy_nonoverlapping(
                        frame.decals.as_ptr(),
                        dec_base.add(d_off) as *mut GpuDecalSeg,
                        d_cnt,
                    );
                }
                let gr = GpuRect { rect, vp };
                Self::set_bytes(enc, c"setVertexBytes:length:atIndex:", &gr, 0);
                Self::set_bytes(enc, c"setFragmentBytes:length:atIndex:", &frame.uniforms, 0);
                let _: () = msg3(enc, c"setFragmentBuffer:offset:atIndex:", self.pet_ell_buf, e_off, 1usize);
                let _: () = msg3(enc, c"setFragmentBuffer:offset:atIndex:", self.pet_dec_buf, d_off, 2usize);
                let _: () = msg3(
                    enc,
                    c"drawPrimitives:vertexStart:vertexCount:",
                    MTL_PRIMITIVE_TRIANGLE_STRIP,
                    0usize,
                    4usize,
                );
            }
        }

        if let Some(d) = dot {
            if d.opts[0] > 0.004 {
                let rect = dot_tight_rect(d, vp_w, vp_h);
                if rect[2] - rect[0] >= 1.0 && rect[3] - rect[1] >= 1.0 {
                    let _: () = msg1(enc, c"setRenderPipelineState:", self.dot_pso);
                    let gr = GpuRect { rect, vp };
                    Self::set_bytes(enc, c"setVertexBytes:length:atIndex:", &gr, 0);
                    Self::set_bytes(enc, c"setFragmentBytes:length:atIndex:", d, 0);
                    let _: () = msg3(
                        enc,
                        c"drawPrimitives:vertexStart:vertexCount:",
                        MTL_PRIMITIVE_TRIANGLE_STRIP,
                        0usize,
                        4usize,
                    );
                }
            }
        }
    }

    pub fn render_scene(
        &self,
        surf: &mut MetalSurface,
        clear: [f32; 4],
        yarns: &[(&GpuYarnUniforms, [f32; 4])],
        pets: &[(&GpuFrame, [f32; 4])],
        dot: Option<&GpuDotUniforms>,
    ) {
        unsafe {
            let drawable: Id = msg0(surf.layer, c"nextDrawable");
            if drawable.is_null() {
                return;
            }
            let tex: Id = msg0(drawable, c"texture");
            let _: () = msg1(self.att0, c"setTexture:", tex);
            let _: () = msg1(
                self.att0,
                c"setClearColor:",
                MTLClearColor {
                    red: clear[0] as f64,
                    green: clear[1] as f64,
                    blue: clear[2] as f64,
                    alpha: clear[3] as f64,
                },
            );

            let cmd: Id = msg0(self.queue, c"commandBuffer");
            let enc: Id = msg1(cmd, c"renderCommandEncoderWithDescriptor:", self.rpd);
            self.encode_scene_commands(
                enc,
                surf.width_pt as f32,
                surf.height_pt as f32,
                yarns,
                pets,
                dot,
            );
            let _: () = msg0(enc, c"endEncoding");
            if surf.presents_with_tx {
                let _: () = msg0(cmd, c"commit");
                let _: () = msg0(cmd, c"waitUntilScheduled");
                let _: () = msg0(drawable, c"present");
            } else {
                let _: () = msg1(cmd, c"presentDrawable:", drawable);
                let _: () = msg0(cmd, c"commit");
            }
        }
    }

    pub fn render_offscreen_scene_bgra(
        &self,
        w_px: usize,
        h_px: usize,
        vp_w: f32,
        vp_h: f32,
        clear: [f32; 4],
        yarns: &[(&GpuYarnUniforms, [f32; 4])],
        pets: &[(&GpuFrame, [f32; 4])],
        dot: Option<&GpuDotUniforms>,
    ) -> Vec<u8> {
        unsafe {
            let desc: Id = msg4(
                cls(c"MTLTextureDescriptor"),
                c"texture2DDescriptorWithPixelFormat:width:height:mipmapped:",
                MTL_PIXEL_FORMAT_BGRA8_UNORM,
                w_px,
                h_px,
                NO,
            );
            let _: () = msg1(desc, c"setUsage:", 5usize);
            let _: () = msg1(desc, c"setStorageMode:", MTL_RESOURCE_STORAGE_MODE_SHARED);
            let tex: Id = msg1(self.device, c"newTextureWithDescriptor:", desc);
            let _: () = msg1(self.att0, c"setTexture:", tex);
            let _: () = msg1(
                self.att0,
                c"setClearColor:",
                MTLClearColor {
                    red: clear[0] as f64,
                    green: clear[1] as f64,
                    blue: clear[2] as f64,
                    alpha: clear[3] as f64,
                },
            );

            let cmd: Id = msg0(self.queue, c"commandBuffer");
            let enc: Id = msg1(cmd, c"renderCommandEncoderWithDescriptor:", self.rpd);
            self.encode_scene_commands(enc, vp_w, vp_h, yarns, pets, dot);
            let _: () = msg0(enc, c"endEncoding");
            let _: () = msg0(cmd, c"commit");
            let _: () = msg0(cmd, c"waitUntilCompleted");

            let mut bytes = vec![0u8; w_px * h_px * 4];
            #[repr(C)]
            struct MTLOrigin { x: usize, y: usize, z: usize }
            #[repr(C)]
            struct MTLSize { width: usize, height: usize, depth: usize }
            #[repr(C)]
            struct MTLRegion { origin: MTLOrigin, size: MTLSize }
            let region = MTLRegion {
                origin: MTLOrigin { x: 0, y: 0, z: 0 },
                size: MTLSize { width: w_px, height: h_px, depth: 1 },
            };
            let f_get: unsafe extern "C" fn(Id, crate::macos::objc::Sel, *mut c_void, usize, MTLRegion, usize) =
                std::mem::transmute(crate::macos::objc::objc_msgSend as *const c_void);
            f_get(
                tex,
                crate::macos::objc::sel(c"getBytes:bytesPerRow:fromRegion:mipmapLevel:"),
                bytes.as_mut_ptr() as *mut c_void,
                w_px * 4,
                region,
                0,
            );
            let _: () = msg0(tex, c"release");
            bytes
        }
    }

    pub fn render_pet_offscreen_bgra(&self, frame: &GpuFrame, width_px: usize, height_px: usize) -> Vec<u8> {
        let u = &frame.uniforms;
        self.render_offscreen_scene_bgra(
            width_px,
            height_px,
            u.viewport_w,
            u.viewport_h,
            [0.0, 0.0, 0.0, 0.0],
            &[],
            &[(frame, [0.0, 0.0, u.viewport_w, u.viewport_h])],
            None,
        )
    }

    pub fn render_yarn_offscreen_bgra(&self, vp_w: f32, vp_h: f32, yarn: &GpuYarnUniforms, width_px: usize, height_px: usize) -> Vec<u8> {
        self.render_offscreen_scene_bgra(
            width_px,
            height_px,
            vp_w,
            vp_h,
            [0.0, 0.0, 0.0, 0.0],
            &[(yarn, [0.0, 0.0, vp_w, vp_h])],
            &[],
            None,
        )
    }

    pub fn render_dot_offscreen_bgra(&self, vp_w: f32, vp_h: f32, dot: &GpuDotUniforms, width_px: usize, height_px: usize) -> Vec<u8> {
        self.render_offscreen_scene_bgra(
            width_px,
            height_px,
            vp_w,
            vp_h,
            [0.0, 0.0, 0.0, 0.0],
            &[],
            &[],
            Some(dot),
        )
    }
}

impl MetalSurface {
    pub fn set_opaque(&self, opaque: bool) {
        unsafe {
            let _: () = msg1(self.layer, c"setOpaque:", if opaque { YES } else { NO });
        }
    }

    pub fn set_presents_with_tx(&mut self, presents_with_tx: bool) {
        if self.presents_with_tx != presents_with_tx {
            self.presents_with_tx = presents_with_tx;
            unsafe {
                let _: () = msg1(
                    self.layer,
                    c"setPresentsWithTransaction:",
                    if presents_with_tx { YES } else { NO },
                );
            }
        }
    }

    pub fn resize(&mut self, w_pt: f64, h_pt: f64, scale: f64) {
        if (self.width_pt - w_pt).abs() < 0.5
            && (self.height_pt - h_pt).abs() < 0.5
            && (self.scale - scale).abs() < 0.01
        {
            return;
        }
        self.width_pt = w_pt;
        self.height_pt = h_pt;
        self.scale = scale;
        unsafe {
            let _: () = msg1(self.layer, c"setContentsScale:", scale);
            let _: () = msg1(self.layer, c"setFrame:", CGRect::new(0.0, 0.0, w_pt, h_pt));
            let _: () = msg1(
                self.layer,
                c"setDrawableSize:",
                CGSize {
                    width: (w_pt * scale).round().max(1.0),
                    height: (h_pt * scale).round().max(1.0),
                },
            );
        }
    }
}

impl Drop for MetalContext {
    fn drop(&mut self) {
        unsafe {
            for obj in [
                self.rpd,
                self.pet_ell_buf,
                self.pet_dec_buf,
                self.pet_pso,
                self.yarn_pso,
                self.dot_pso,
                self.queue,
                self.device,
            ] {
                if !obj.is_null() {
                    let _: () = msg0(obj, c"release");
                }
            }
        }
    }
}
