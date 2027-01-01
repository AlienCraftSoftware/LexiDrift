//! Films the screen or one window to `film.mp4`, and keeps the last picture that changed as `film.png`.

use crate::run::Done;
use std::error::Error;
use std::path::{Path, PathBuf};
use windows::Win32::Foundation::HWND;
use windows_capture::capture::{CaptureControl, Context, GraphicsCaptureApiHandler};
use windows_capture::encoder::{
    AudioSettingsBuilder, ContainerSettingsBuilder, ImageFormat, VideoEncoder, VideoRateControl,
    VideoSettingsBuilder, VideoSettingsSubType,
};
use windows_capture::frame::Frame;
use windows_capture::graphics_capture_api::{GraphicsCaptureApi, InternalCaptureControl};
use windows_capture::monitor::Monitor;
use windows_capture::settings::{
    ColorFormat, CursorCaptureSettings, DirtyRegionSettings, DrawBorderSettings, GraphicsCaptureItemType,
    MinimumUpdateIntervalSettings, SecondaryWindowSettings, Settings,
};
use windows_capture::window::Window;

type Trouble = Box<dyn Error + Send + Sync>;

/// From 0 to 100. Letters stay sharp.
const QUALITY: u32 = 70;
/// For encoders that cannot hold a quality.
const BITRATE: u32 = 5_000_000;

struct Camera {
    film: Option<VideoEncoder>,
    picture: PathBuf,
    wants_picture: bool,
}

impl GraphicsCaptureApiHandler for Camera {
    type Flags = (PathBuf, u32, u32);
    type Error = Trouble;

    fn new(context: Context<Self::Flags>) -> Result<Self, Trouble> {
        let (folder, width, height) = context.flags;
        // H.264, because Windows can make it without a graphics card, as on a virtual machine. HEVC it cannot.
        let plain = || {
            VideoSettingsBuilder::new(width, height)
                .sub_type(VideoSettingsSubType::H264)
                .frame_rate(30)
                .bitrate(BITRATE)
        };
        let start = |video| {
            let (sound, file) = (AudioSettingsBuilder::new().disabled(true), ContainerSettingsBuilder::new());
            VideoEncoder::new(video, sound, file, folder.join("film.mp4"))
        };
        // Not every encoder can hold a quality.
        let film =
            start(plain().rate_control(VideoRateControl::Quality(QUALITY))).or_else(|_| start(plain()))?;
        Ok(Self { film: Some(film), picture: folder.join("film.png"), wants_picture: true })
    }

    fn on_frame_arrived(&mut self, frame: &mut Frame, _: InternalCaptureControl) -> Result<(), Trouble> {
        if let Some(film) = &mut self.film {
            film.send_frame(frame)?;
        }
        if self.wants_picture {
            frame.save_as_image(&self.picture, ImageFormat::Png)?;
            self.wants_picture = false;
        }
        Ok(())
    }
}

pub struct Film(CaptureControl<Camera, Trouble>);

impl Film {
    /// The suggestion under a word is a window of its own, so a real test films the screen.
    pub fn of_screen(folder: &Path) -> Done<Self> {
        let screen = Monitor::primary()?;
        let size = (screen.width()?, screen.height()?);
        Self::start(screen, size, folder)
    }

    pub fn of_window(window: HWND, folder: &Path) -> Done<Self> {
        let window = Window::from_raw_hwnd(window.0);
        let size = (window.width()?.try_into()?, window.height()?.try_into()?);
        Self::start(window, size, folder)
    }

    fn start<T>(what: T, (width, height): (u32, u32), folder: &Path) -> Done<Self>
    where
        T: TryInto<GraphicsCaptureItemType> + Send + 'static,
    {
        // Windows 10 always draws a yellow edge around what is filmed.
        let edge = if GraphicsCaptureApi::is_border_settings_supported().unwrap_or(false) {
            DrawBorderSettings::WithoutBorder
        } else {
            DrawBorderSettings::Default
        };
        let settings = Settings::new(
            what,
            CursorCaptureSettings::WithoutCursor,
            edge,
            SecondaryWindowSettings::Default,
            MinimumUpdateIntervalSettings::Default,
            DirtyRegionSettings::Default,
            ColorFormat::Bgra8,
            // Films need even numbers.
            (folder.to_path_buf(), width & !1, height & !1),
        );
        Ok(Self(Camera::start_free_threaded(settings).map_err(|why| format!("filming: {why}"))?))
    }

    pub fn finish(self) -> Done {
        let camera = self.0.callback();
        camera.lock().wants_picture = true;
        // Pictures only come when something changes, and the blinking cursor does that about twice a second.
        std::thread::sleep(std::time::Duration::from_millis(1500));
        self.0.stop().map_err(|why| format!("filming: {why}"))?;
        if let Some(film) = camera.lock().film.take() {
            film.finish()?;
        }
        Ok(())
    }
}
