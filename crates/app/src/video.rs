//! Writes pictures into an MP4 with the encoder that comes with Windows.

use std::fmt;

/// Why a video couldn't be made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VideoError {
    /// Editions of Windows without its media features have no encoder.
    NoEncoder,
    NotSaved,
    Stopped,
}

impl fmt::Display for VideoError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(match self {
            Self::NoEncoder => {
                "Windows has no video encoder on this PC. Add \"Media Feature Pack\" under Optional features in \
                 Windows Settings, then try again."
            }
            Self::NotSaved => "The video couldn't be saved. Check that there's room on your disk, then try again.",
            Self::Stopped => "Stopped.",
        })
    }
}

/// The layout encoders take: brightness for every pixel, then colour for every
/// four, in the range and matrix HD video uses.
#[cfg_attr(not(any(windows, test)), allow(dead_code))]
fn nv12(rgba: &[u8], width: usize, height: usize, out: &mut [u8]) {
    let (luma, chroma) = out.split_at_mut(width * height);
    for (pixel, y) in rgba.as_chunks::<4>().0.iter().zip(luma) {
        let [r, g, b] = [pixel[0], pixel[1], pixel[2]].map(i32::from);
        *y = (((47 * r + 157 * g + 16 * b + 128) >> 8) + 16) as u8;
    }
    for (row, out) in chroma.chunks_exact_mut(width).enumerate() {
        for (column, uv) in out.as_chunks_mut::<2>().0.iter_mut().enumerate() {
            let at = |x: usize, y: usize, c: usize| i32::from(rgba[((row * 2 + y) * width + column * 2 + x) * 4 + c]);
            let [r, g, b] = [0, 1, 2].map(|c| (at(0, 0, c) + at(1, 0, c) + at(0, 1, c) + at(1, 1, c) + 2) / 4);
            uv[0] = (((-26 * r - 86 * g + 112 * b + 128) >> 8) + 128) as u8;
            uv[1] = (((112 * r - 102 * g - 10 * b + 128) >> 8) + 128) as u8;
        }
    }
}

#[cfg(windows)]
pub use mp4::Mp4;

#[cfg(windows)]
mod mp4 {
    use std::ffi::c_void;
    use std::path::Path;

    use windows::Win32::Media::MediaFoundation::{
        IMFMediaBuffer, IMFMediaType, IMFSample, IMFSinkWriter, MF_MT_AVG_BITRATE, MF_MT_FRAME_RATE, MF_MT_FRAME_SIZE,
        MF_MT_INTERLACE_MODE, MF_MT_MAJOR_TYPE, MF_MT_PIXEL_ASPECT_RATIO, MF_MT_SUBTYPE, MF_MT_VIDEO_NOMINAL_RANGE,
        MF_MT_YUV_MATRIX, MF_VERSION, MFMediaType_Video, MFNominalRange_16_235, MFSTARTUP_LITE, MFVideoFormat_H264,
        MFVideoFormat_NV12, MFVideoInterlace_Progressive, MFVideoTransferMatrix_BT709,
    };
    use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize};
    use windows::Win32::System::LibraryLoader::{GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW};
    use windows::core::{GUID, HRESULT, HSTRING, Interface, PCSTR, PCWSTR, Result, s, w};

    use super::{VideoError, nv12};

    type Startup = unsafe extern "system" fn(u32, u32) -> HRESULT;
    type Shutdown = unsafe extern "system" fn() -> HRESULT;
    type CreateWriter =
        unsafe extern "system" fn(PCWSTR, *mut c_void, *mut c_void, *mut Option<IMFSinkWriter>) -> HRESULT;
    type CreateType = unsafe extern "system" fn(*mut Option<IMFMediaType>) -> HRESULT;
    type CreateBuffer = unsafe extern "system" fn(u32, *mut Option<IMFMediaBuffer>) -> HRESULT;
    type CreateSample = unsafe extern "system" fn(*mut Option<IMFSample>) -> HRESULT;

    /// Found when first needed: linking them would stop Companion from opening
    /// at all on a Windows without them.
    #[derive(Clone, Copy)]
    struct Media {
        startup: Startup,
        shutdown: Shutdown,
        writer: CreateWriter,
        kind: CreateType,
        buffer: CreateBuffer,
        sample: CreateSample,
    }

    impl Media {
        fn find() -> Option<Self> {
            let library = |name: PCWSTR| {
                // SAFETY: the name is a constant, and only the system folder is searched.
                unsafe { LoadLibraryExW(name, None, LOAD_LIBRARY_SEARCH_SYSTEM32) }.ok()
            };
            let (core, files) = (library(w!("mfplat.dll"))?, library(w!("mfreadwrite.dll"))?);
            macro_rules! find {
                ($library:expr, $name:expr, $kind:ty) => {{
                    let name: PCSTR = $name;
                    // SAFETY: the library stays loaded, and the name is a constant.
                    let found = unsafe { GetProcAddress($library, name) }?;
                    // SAFETY: the type is the one Windows documents for this name.
                    unsafe { std::mem::transmute::<unsafe extern "system" fn() -> isize, $kind>(found) }
                }};
            }
            Some(Self {
                startup: find!(core, s!("MFStartup"), Startup),
                shutdown: find!(core, s!("MFShutdown"), Shutdown),
                writer: find!(files, s!("MFCreateSinkWriterFromURL"), CreateWriter),
                kind: find!(core, s!("MFCreateMediaType"), CreateType),
                buffer: find!(core, s!("MFCreateMemoryBuffer"), CreateBuffer),
                sample: find!(core, s!("MFCreateSample"), CreateSample),
            })
        }
    }

    /// Starts Windows' media features on this thread, and ends them again.
    struct Session {
        media: Media,
        com: bool,
    }

    impl Session {
        fn start() -> Option<Self> {
            let media = Media::find()?;
            // SAFETY: undone when the session is dropped, on this same thread.
            let com = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok();
            let session = Self { media, com };
            // SAFETY: takes two numbers.
            if unsafe { (media.startup)(MF_VERSION, MFSTARTUP_LITE) }.is_err() {
                let Self { com, .. } = *std::mem::ManuallyDrop::new(session);
                if com {
                    // SAFETY: pairs with the start above.
                    unsafe { CoUninitialize() };
                }
                return None;
            }
            Some(session)
        }
    }

    impl Drop for Session {
        fn drop(&mut self) {
            // SAFETY: both pair with a successful start on this thread, and
            // everything made since has been released: see the order in `Mp4`.
            unsafe {
                let _ = (self.media.shutdown)();
                if self.com {
                    CoUninitialize();
                }
            }
        }
    }

    fn made<T: Interface>(make: impl FnOnce(*mut Option<T>) -> HRESULT) -> Result<T> {
        let mut found = None;
        make(&mut found).ok()?;
        found.ok_or_else(windows::core::Error::empty)
    }

    /// Two numbers in one, the way media types keep sizes and rates.
    fn pair(first: u32, second: u32) -> u64 {
        u64::from(first) << 32 | u64::from(second)
    }

    pub struct Mp4 {
        // Released before the session ends.
        writer: IMFSinkWriter,
        stream: u32,
        width: usize,
        height: usize,
        rate: u32,
        frames: i64,
        planes: Vec<u8>,
        session: Session,
    }

    impl Mp4 {
        /// Both sides must be even.
        pub fn create(path: &Path, width: u32, height: u32, rate: u32) -> std::result::Result<Self, VideoError> {
            let session = Session::start().ok_or(VideoError::NoEncoder)?;
            let media = session.media;
            // SAFETY: the name outlives the call, and no options are given.
            let writer = made(|out| unsafe {
                (media.writer)(PCWSTR(HSTRING::from(path).as_ptr()), std::ptr::null_mut(), std::ptr::null_mut(), out)
            })
            .map_err(|_| VideoError::NotSaved)?;
            let stream = Self::streams(media, &writer, width, height, rate).map_err(|_| VideoError::NoEncoder)?;
            let (width, height) = (width as usize, height as usize);
            let planes = vec![0; width * height * 3 / 2];
            Ok(Self { writer, stream, width, height, rate, frames: 0, planes, session })
        }

        fn streams(media: Media, writer: &IMFSinkWriter, width: u32, height: u32, rate: u32) -> Result<u32> {
            let kind = |format: &GUID| -> Result<IMFMediaType> {
                // SAFETY: Windows stores a new object through the pointer.
                let kind = made(|out| unsafe { (media.kind)(out) })?;
                // SAFETY: every key takes a value of the kind it is given.
                unsafe {
                    kind.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
                    kind.SetGUID(&MF_MT_SUBTYPE, format)?;
                    kind.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32)?;
                    kind.SetUINT64(&MF_MT_FRAME_SIZE, pair(width, height))?;
                    kind.SetUINT64(&MF_MT_FRAME_RATE, pair(rate, 1))?;
                    kind.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, pair(1, 1))?;
                    kind.SetUINT32(&MF_MT_YUV_MATRIX, MFVideoTransferMatrix_BT709.0 as u32)?;
                    kind.SetUINT32(&MF_MT_VIDEO_NOMINAL_RANGE, MFNominalRange_16_235.0 as u32)?;
                }
                Ok(kind)
            };
            let wanted = kind(&MFVideoFormat_H264)?;
            // Flat colours and thin lines need little; this keeps a minute under 40 MB.
            // SAFETY: the types were filled in above and outlive the calls.
            unsafe {
                wanted.SetUINT32(&MF_MT_AVG_BITRATE, 5_000_000)?;
                let stream = writer.AddStream(&wanted)?;
                writer.SetInputMediaType(stream, &kind(&MFVideoFormat_NV12)?, None)?;
                writer.BeginWriting()?;
                Ok(stream)
            }
        }

        /// Adds one picture, as rows of RGBA of the size the video was made for.
        pub fn add(&mut self, rgba: &[u8]) -> std::result::Result<(), VideoError> {
            assert_eq!(rgba.len(), self.width * self.height * 4, "a picture of the video's size");
            nv12(rgba, self.width, self.height, &mut self.planes);
            self.write().map_err(|_| VideoError::NotSaved)
        }

        fn write(&mut self) -> Result<()> {
            let media = self.session.media;
            let length = self.planes.len() as u32;
            // SAFETY: Windows stores a new object through each pointer.
            let (buffer, sample) =
                unsafe { (made(|out| (media.buffer)(length, out))?, made(|out| (media.sample)(out))?) };
            let time = |frame: i64| frame * 10_000_000 / i64::from(self.rate);
            // SAFETY: a locked buffer has room for the length it was made with,
            // and nothing else has seen this one yet.
            unsafe {
                let mut to = std::ptr::null_mut();
                buffer.Lock(&mut to, None, None)?;
                std::ptr::copy_nonoverlapping(self.planes.as_ptr(), to, self.planes.len());
                buffer.Unlock()?;
                buffer.SetCurrentLength(length)?;
                sample.AddBuffer(&buffer)?;
                sample.SetSampleTime(time(self.frames))?;
                sample.SetSampleDuration(time(self.frames + 1) - time(self.frames))?;
                self.writer.WriteSample(self.stream, &sample)?;
            }
            self.frames += 1;
            Ok(())
        }

        /// The file only plays once this is done.
        pub fn finish(self) -> std::result::Result<(), VideoError> {
            // SAFETY: the last call on the writer.
            unsafe { self.writer.Finalize() }.map_err(|_| VideoError::NotSaved)
        }
    }

    #[cfg(test)]
    mod tests {
        use windows::Win32::Media::MediaFoundation::{
            MF_PD_DURATION, MF_SOURCE_READER_FIRST_VIDEO_STREAM, MF_SOURCE_READER_MEDIASOURCE,
            MFCreateSourceReaderFromURL,
        };

        use super::*;

        #[test]
        fn windows_can_play_what_was_written() {
            let path = std::env::temp_dir().join(format!("aventas-video-{}.mp4", std::process::id()));
            let (width, height, rate) = (1920, 1080, 30);
            let mut video = Mp4::create(&path, width, height, rate).unwrap();
            for frame in 0..45u8 {
                video.add(&[frame * 5, 80, 200, 255].repeat((width * height) as usize)).unwrap();
            }
            video.finish().unwrap();

            let _session = Session::start().unwrap();
            // SAFETY: the name outlives the call, and every read is of the kind
            // its key has.
            unsafe {
                let name = HSTRING::from(path.as_path());
                let reader = MFCreateSourceReaderFromURL(&name, None).unwrap();
                let video = MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32;
                let kind = reader.GetNativeMediaType(video, 0).unwrap();
                assert_eq!(kind.GetGUID(&MF_MT_SUBTYPE).unwrap(), MFVideoFormat_H264);
                assert_eq!(kind.GetUINT64(&MF_MT_FRAME_SIZE).unwrap(), pair(width, height));
                let all = MF_SOURCE_READER_MEDIASOURCE.0 as u32;
                let length = reader.GetPresentationAttribute(all, &MF_PD_DURATION).unwrap();
                let length = u64::try_from(&length).unwrap();
                assert!((14_000_000..16_000_000).contains(&length), "{length}");
            }
            assert!(std::fs::metadata(&path).unwrap().len() > 1_000);
            std::fs::remove_file(path).unwrap();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colours_match_the_hd_standard() {
        let of = |rgb: [u8; 3]| {
            let mut out = [0; 6];
            nv12(&[rgb[0], rgb[1], rgb[2], 255].repeat(4), 2, 2, &mut out);
            [out[0], out[4], out[5]]
        };
        let near = |a: [u8; 3], b: [u8; 3]| a.iter().zip(b).all(|(a, b)| a.abs_diff(b) <= 1);
        assert!(near(of([0; 3]), [16, 128, 128]));
        assert!(near(of([255; 3]), [235, 128, 128]));
        assert!(near(of([255, 0, 0]), [63, 102, 240]), "{:?}", of([255, 0, 0]));
        assert!(near(of([0, 0, 255]), [32, 240, 118]), "{:?}", of([0, 0, 255]));
    }
}
