//! A window and a speaker, straight from Windows.

use crate::Event;
use rsc_client::game::{Button, Key};
use std::{cell::RefCell, ffi::c_void, io, mem::size_of, ptr::{null, null_mut}, sync::mpsc::{Receiver, Sender, channel}, thread};

type Handle = *mut c_void;

#[repr(C)]
struct WindowClass {
    style: u32,
    procedure: unsafe extern "system" fn(Handle, u32, usize, isize) -> isize,
    class_extra: i32,
    window_extra: i32,
    instance: Handle,
    icon: Handle,
    cursor: Handle,
    background: Handle,
    menu: *const u16,
    name: *const u16,
}

#[repr(C)]
#[derive(Default)]
struct Rect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[repr(C)]
struct Message {
    window: Handle,
    message: u32,
    w: usize,
    l: isize,
    time: u32,
    x: i32,
    y: i32,
    private: u32,
}

/// A header without a palette.
#[repr(C)]
struct BitmapInfo {
    size: u32,
    width: i32,
    height: i32,
    planes: u16,
    bits: u16,
    compression: u32,
    image_size: u32,
    x_per_meter: i32,
    y_per_meter: i32,
    colours_used: u32,
    colours_important: u32,
}

#[repr(C)]
struct WaveFormat {
    tag: u16,
    channels: u16,
    samples_per_second: u32,
    bytes_per_second: u32,
    block: u16,
    bits: u16,
    extra: u16,
}

#[repr(C)]
struct WaveHeader {
    data: *mut i16,
    length: u32,
    recorded: u32,
    user: usize,
    flags: u32,
    loops: u32,
    next: *mut WaveHeader,
    reserved: usize,
}

#[link(name = "user32")]
unsafe extern "system" {
    fn SetProcessDpiAwarenessContext(context: isize) -> i32;
    fn GetSystemMetrics(index: i32) -> i32;
    fn LoadCursorW(instance: Handle, name: *const u16) -> Handle;
    fn RegisterClassW(class: *const WindowClass) -> u16;
    fn AdjustWindowRect(rect: *mut Rect, style: u32, menu: i32) -> i32;
    fn CreateWindowExW(
        extra_style: u32, class: *const u16, title: *const u16, style: u32, x: i32, y: i32, width: i32, height: i32,
        parent: Handle, menu: Handle, instance: Handle, parameter: *const c_void,
    ) -> Handle;
    fn GetMessageW(message: *mut Message, window: Handle, first: u32, last: u32) -> i32;
    fn TranslateMessage(message: *const Message) -> i32;
    fn DispatchMessageW(message: *const Message) -> isize;
    fn DefWindowProcW(window: Handle, message: u32, w: usize, l: isize) -> isize;
    fn PostQuitMessage(code: i32);
    fn GetClientRect(window: Handle, rect: *mut Rect) -> i32;
    fn SetCapture(window: Handle) -> Handle;
    fn ReleaseCapture() -> i32;
    fn GetDC(window: Handle) -> Handle;
    fn ReleaseDC(window: Handle, context: Handle) -> i32;
}

#[link(name = "gdi32")]
unsafe extern "system" {
    fn StretchDIBits(
        context: Handle, x: i32, y: i32, width: i32, height: i32, from_x: i32, from_y: i32, from_width: i32, from_height: i32,
        bits: *const i32, info: *const BitmapInfo, usage: u32, operation: u32,
    ) -> i32;
    fn PatBlt(context: Handle, x: i32, y: i32, width: i32, height: i32, operation: u32) -> i32;
}

#[link(name = "winmm")]
unsafe extern "system" {
    fn timeBeginPeriod(milliseconds: u32) -> u32;
    fn waveOutOpen(out: *mut Handle, device: u32, format: *const WaveFormat, callback: usize, instance: usize, flags: u32) -> u32;
    fn waveOutPrepareHeader(out: Handle, header: *mut WaveHeader, size: u32) -> u32;
    fn waveOutUnprepareHeader(out: Handle, header: *mut WaveHeader, size: u32) -> u32;
    fn waveOutWrite(out: Handle, header: *mut WaveHeader, size: u32) -> u32;
    fn waveOutReset(out: Handle) -> u32;
    fn waveOutClose(out: Handle) -> u32;
}

/// What the window's own thread needs to know when something happens to it.
struct Listener {
    events: Sender<Event>,
    size: (i32, i32),
}

thread_local! {
    static LISTENER: RefCell<Option<Listener>> = const { RefCell::new(None) };
}

/// Where the picture goes in the window: left, top, width and height. It grows in whole steps to stay sharp.
fn place(window: Handle, (width, height): (i32, i32)) -> [i32; 4] {
    let mut inside = Rect::default();
    // SAFETY: `inside` outlives the call. A window that is gone leaves it empty.
    unsafe { GetClientRect(window, &mut inside) };
    let (wide, high) = (inside.right.max(1), inside.bottom.max(1));
    let (across, down) = match (wide / width).min(high / height) {
        0 if wide * height < high * width => (wide, (wide * height / width).max(1)),
        0 => ((high * width / height).max(1), high),
        scale => (width * scale, height * scale),
    };
    [(wide - across) / 2, (high - down) / 2, across, down]
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

fn held_key(code: usize) -> Option<Key> {
    match code {
        0x25 => Some(Key::Left),
        0x27 => Some(Key::Right),
        0x70 => Some(Key::F1),
        _ => None,
    }
}

unsafe extern "system" fn procedure(window: Handle, message: u32, w: usize, l: isize) -> isize {
    const DESTROY: u32 = 0x2;
    const FOCUS_LOST: u32 = 0x8;
    const ERASE_BACKGROUND: u32 = 0x14;
    const KEY_DOWN: u32 = 0x100;
    const KEY_UP: u32 = 0x101;
    const CHARACTER: u32 = 0x102;
    const MOUSE_MOVE: u32 = 0x200;
    const LEFT_DOWN: u32 = 0x201;
    const LEFT_UP: u32 = 0x202;
    const RIGHT_DOWN: u32 = 0x204;
    const RIGHT_UP: u32 = 0x205;

    let send = |event: Event| LISTENER.with_borrow(|listener| {
        if let Some(listener) = listener {
            // The game may just have ended, which is no reason to stop here.
            _ = listener.events.send(event);
        }
    });
    let mouse = || {
        let size = LISTENER.with_borrow(|listener| listener.as_ref().map_or((1, 1), |listener| listener.size));
        let [left, top, width, height] = place(window, size);
        let (x, y) = (i32::from(l as i16), i32::from((l >> 16) as i16));
        ((x - left) * size.0 / width, (y - top) * size.1 / height)
    };
    match message {
        MOUSE_MOVE => {
            let (x, y) = mouse();
            send(Event::Move(x, y));
        }
        LEFT_DOWN | RIGHT_DOWN => {
            // Keeps the release coming here when the mouse leaves the window.
            // SAFETY: `window` is the one this was called for.
            unsafe { SetCapture(window) };
            let (x, y) = mouse();
            send(Event::Down(x, y, if message == LEFT_DOWN { Button::Left } else { Button::Right }));
        }
        LEFT_UP | RIGHT_UP => {
            // SAFETY: no requirements.
            unsafe { ReleaseCapture() };
            let (x, y) = mouse();
            send(Event::Up(x, y));
        }
        KEY_DOWN => if let Some(key) = held_key(w) {
            send(Event::KeyDown(key));
        },
        KEY_UP => if let Some(key) = held_key(w) {
            send(Event::KeyUp(key));
        },
        CHARACTER => match char::from_u32(w as u32) {
            Some('\u{8}') => send(Event::KeyDown(Key::Backspace)),
            Some('\r' | '\n') => send(Event::KeyDown(Key::Enter)),
            Some('\t') => send(Event::KeyDown(Key::Tab)),
            Some(letter) => send(Event::KeyDown(Key::Char(letter))),
            // Half of a character that the game could not show anyway.
            None => {}
        },
        FOCUS_LOST => {
            send(Event::KeyUp(Key::Left));
            send(Event::KeyUp(Key::Right));
        }
        // The game draws over everything soon enough, and clearing first would flicker.
        ERASE_BACKGROUND => return 1,
        DESTROY => {
            send(Event::Close);
            // SAFETY: no requirements.
            unsafe { PostQuitMessage(0) };
        }
        // SAFETY: passes on what Windows passed in.
        _ => return unsafe { DefWindowProcW(window, message, w, l) },
    }
    0
}

/// Creates the window. It belongs to the calling thread, which has to handle its messages.
fn create(title: &str, (width, height): (i32, i32)) -> io::Result<Handle> {
    const REDRAW_ON_RESIZE: u32 = 3;
    const PER_MONITOR_AWARE: isize = -4;
    const SCREEN_HEIGHT: i32 = 1;
    const ARROW: usize = 32512;
    const OVERLAPPED_VISIBLE: u32 = 0x10cf_0000;
    const DEFAULT: i32 = i32::MIN;
    let (class_name, title) = (wide("rsc-desktop"), wide(title));
    // SAFETY: every pointer is to something that lives until the end of this function, and Windows copies what it keeps.
    unsafe {
        // Older versions of Windows do without. The picture is only less sharp then.
        SetProcessDpiAwarenessContext(PER_MONITOR_AWARE);
        let class = WindowClass {
            style: REDRAW_ON_RESIZE,
            procedure,
            class_extra: 0,
            window_extra: 0,
            instance: null_mut(),
            icon: null_mut(),
            cursor: LoadCursorW(null_mut(), ARROW as *const u16),
            background: null_mut(),
            menu: null(),
            name: class_name.as_ptr(),
        };
        if RegisterClassW(&class) == 0 {
            return Err(io::Error::last_os_error());
        }
        let scale = (GetSystemMetrics(SCREEN_HEIGHT) * 3 / 4 / height).max(1);
        let mut rect = Rect { right: width * scale, bottom: height * scale, ..Rect::default() };
        AdjustWindowRect(&mut rect, OVERLAPPED_VISIBLE, 0);
        let window = CreateWindowExW(
            0, class_name.as_ptr(), title.as_ptr(), OVERLAPPED_VISIBLE, DEFAULT, DEFAULT, rect.right - rect.left,
            rect.bottom - rect.top, null_mut(), null_mut(), null_mut(), null(),
        );
        if window.is_null() { Err(io::Error::last_os_error()) } else { Ok(window) }
    }
}

pub struct Window {
    handle: Handle,
    size: (i32, i32),
}

impl Window {
    /// Opens a window on a thread of its own, so that the game goes on while it is dragged.
    pub fn open(title: &'static str, width: i32, height: i32) -> io::Result<(Self, Receiver<Event>)> {
        let (events, received) = channel();
        let (opened, result) = channel();
        let size = (width, height);
        thread::spawn(move || {
            LISTENER.set(Some(Listener { events, size }));
            let window = create(title, size);
            let failed = window.is_err();
            // `open` waits for this.
            _ = opened.send(window.map(|window| window as usize));
            if failed {
                return;
            }
            let mut message = Message { window: null_mut(), message: 0, w: 0, l: 0, time: 0, x: 0, y: 0, private: 0 };
            // SAFETY: `message` outlives the calls.
            unsafe {
                while GetMessageW(&mut message, null_mut(), 0, 0) > 0 {
                    TranslateMessage(&message);
                    DispatchMessageW(&message);
                }
            }
        });
        // Lets `sleep` wake up on time.
        // SAFETY: no requirements.
        unsafe { timeBeginPeriod(1) };
        let handle = result.recv().map_err(io::Error::other)??;
        Ok((Self { handle: handle as Handle, size }, received))
    }

    /// Shows a picture of the size given to `open`, as 0xRRGGBB pixels.
    pub fn show(&self, pixels: &[i32]) {
        const COPY: u32 = 0x00cc_0020;
        const BLACK: u32 = 0x42;
        let (width, height) = self.size;
        assert!(pixels.len() >= (width * height) as usize);
        let info = BitmapInfo {
            size: size_of::<BitmapInfo>() as u32,
            width,
            // Negative because the first row is the top one.
            height: -height,
            planes: 1,
            bits: 32,
            compression: 0,
            image_size: 0,
            x_per_meter: 0,
            y_per_meter: 0,
            colours_used: 0,
            colours_important: 0,
        };
        let [left, top, across, down] = place(self.handle, self.size);
        // SAFETY: `pixels` holds the whole picture, as checked above. With the window gone there is nothing to draw on,
        // which these calls report and nobody needs to know.
        unsafe {
            let context = GetDC(self.handle);
            if context.is_null() {
                return;
            }
            StretchDIBits(context, left, top, across, down, 0, 0, width, height, pixels.as_ptr(), &info, 0, COPY);
            let (right, bottom) = (left + across, top + down);
            for [x, y, wide, high] in [
                [0, 0, right + left + 1, top], [0, bottom, right + left + 1, top + 1], [0, top, left, down], [right, top, left + 1, down],
            ] {
                PatBlt(context, x, y, wide, high, BLACK);
            }
            ReleaseDC(self.handle, context);
        }
    }
}

/// A sound that Windows is playing. Both parts have to stay where they are until it is done.
struct Playing {
    header: Box<WaveHeader>,
    _samples: Vec<i16>,
}

pub struct Speaker {
    out: Handle,
    playing: Option<Playing>,
}

impl Speaker {
    /// Returns `None` if the computer has nothing to play sound on.
    pub fn open() -> Option<Self> {
        const ANY_DEVICE: u32 = u32::MAX;
        let format = WaveFormat {
            tag: 1, channels: 1, samples_per_second: 8000, bytes_per_second: 16000, block: 2, bits: 16, extra: 0,
        };
        let mut out = null_mut();
        // SAFETY: both pointers are valid during the call.
        let error = unsafe { waveOutOpen(&mut out, ANY_DEVICE, &format, 0, 0, 0) };
        (error == 0).then_some(Self { out, playing: None })
    }

    /// Plays a sound instead of the one before.
    pub fn play(&mut self, mut samples: Vec<i16>) {
        self.stop();
        let mut header = Box::new(WaveHeader {
            data: samples.as_mut_ptr(),
            length: (samples.len() * 2) as u32,
            recorded: 0,
            user: 0,
            flags: 0,
            loops: 0,
            next: null_mut(),
            reserved: 0,
        });
        // SAFETY: the header and samples live in `playing` until `stop` has taken them back from Windows.
        unsafe {
            if waveOutPrepareHeader(self.out, &mut *header, size_of::<WaveHeader>() as u32) == 0 {
                waveOutWrite(self.out, &mut *header, size_of::<WaveHeader>() as u32);
                self.playing = Some(Playing { header, _samples: samples });
            }
        }
    }

    fn stop(&mut self) {
        if let Some(mut playing) = self.playing.take() {
            // SAFETY: the header is the one that `play` prepared. After the reset Windows no longer uses it.
            unsafe {
                waveOutReset(self.out);
                waveOutUnprepareHeader(self.out, &mut *playing.header, size_of::<WaveHeader>() as u32);
            }
        }
    }
}

impl Drop for Speaker {
    fn drop(&mut self) {
        self.stop();
        // SAFETY: nothing uses it after this.
        unsafe { waveOutClose(self.out) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    /// Needs a computer that can play sound. Plays silence.
    #[test]
    #[ignore]
    fn sound_plays_to_the_end() {
        const DONE: u32 = 1;
        let mut speaker = Speaker::open().expect("nothing to play sound on");
        speaker.play(vec![0; 80_000]);
        speaker.play(vec![0; 4000]);
        let start = Instant::now();
        let playing = speaker.playing.as_ref().expect("Windows refused the sound");
        // SAFETY: the header is valid as long as `playing`. Windows changes the flags from another thread.
        while unsafe { (&raw const playing.header.flags).read_volatile() } & DONE == 0 {
            assert!(start.elapsed() < Duration::from_secs(5), "the first sound was not replaced");
            thread::sleep(Duration::from_millis(5));
        }
        assert!(start.elapsed() > Duration::from_millis(300), "half a second was over after {:?}", start.elapsed());
    }
}
