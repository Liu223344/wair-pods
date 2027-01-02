//! Thread-local adapter for OpenAL Soft loopback (native/openal.cc).

use std::ffi::c_void;
use std::io;
use std::ptr::NonNull;

use libloading::Library;
use wair_core::device::HeadPose;

use crate::models::catalog;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SpatialStatus {
    #[default]
    Idle,
    Active,
    Unsupported,
    Failed,
}

type Create = unsafe extern "C" fn(i32) -> *mut c_void;
type Render = unsafe extern "C" fn(*mut c_void, *const f32, *mut f32, i32, f32, f32) -> i32;
type Destroy = unsafe extern "C" fn(*mut c_void);

pub(super) struct Renderer {
    context: NonNull<c_void>,
    render: Render,
    destroy: Destroy,
    _library: Library,
}

impl Renderer {
    pub fn new(rate: u32) -> io::Result<Self> {
        let library = catalog::load_library(&catalog::app_dir()?, "wair_openal.dll")?;
        // SAFETY: native/openal.cc exports the C signatures above. The mixer owns the
        // context and keeps the DLL loaded until destruction on this same thread.
        unsafe {
            let create = *catalog::symbol::<Create>(&library, b"wair_openal_create\0")?;
            let render = *catalog::symbol::<Render>(&library, b"wair_openal_render\0")?;
            let destroy = *catalog::symbol::<Destroy>(&library, b"wair_openal_destroy\0")?;
            let context = NonNull::new(create(rate as i32)).ok_or_else(|| io::Error::other("OpenAL Soft HRTF unavailable"))?;
            Ok(Self { context, render, destroy, _library: library })
        }
    }

    pub fn process(&mut self, stereo: &mut [f32], scratch: &mut [f32], pose: HeadPose) -> bool {
        if stereo.is_empty() {
            return true;
        }
        if !stereo.len().is_multiple_of(2) || stereo.len() > i32::MAX as usize || scratch.len() < stereo.len() {
            return false;
        }
        let output = &mut scratch[..stereo.len()];
        let frames = (stereo.len() / 2) as i32;
        // SAFETY: both slices cover the requested stereo frames. The synchronous
        // loopback callbacks release the input before returning to Rust.
        let ok = unsafe {
            (self.render)(self.context.as_ptr(), stereo.as_ptr(), output.as_mut_ptr(), frames, pose.yaw, pose.pitch)
        };
        if ok == 0 {
            return false;
        }
        stereo.copy_from_slice(output);
        true
    }
}

impl Drop for Renderer {
    fn drop(&mut self) {
        // SAFETY: this is the unique handle returned by create.
        unsafe { (self.destroy)(self.context.as_ptr()) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requires native/build-openal.ps1"]
    fn openal_renders_stereo_and_tracks_yaw_across_wasapi_periods() {
        for rate in [44100, 48000] {
            let mut renderer = Renderer::new(rate).unwrap();
            let mut scratch = vec![0.0; 4096];
            for yaw in [0.0, 65.0, -65.0] {
                let pose = HeadPose { yaw, ..HeadPose::default() };
                let mut silence = [0.0; 2048];
                assert!(renderer.process(&mut silence, &mut scratch, pose));
                let mut energy = [0.0; 2];
                for frames in [1, 17, 128, 441, 480, 1537] {
                    let mut samples = vec![0.0; frames * 2];
                    if frames == 1 {
                        samples[0] = 0.5;
                    }
                    assert!(renderer.process(&mut samples, &mut scratch, pose));
                    for (i, x) in samples.iter().enumerate() {
                        assert!(x.is_finite());
                        energy[i % 2] += x * x;
                    }
                }
                assert!(energy.iter().all(|e| *e > 0.0), "{rate} {yaw} {energy:?}");
                assert_eq!(energy[0] > energy[1], yaw >= 0.0, "{rate} {yaw} {energy:?}");
            }
        }
    }
}
