//! The game in a window of its own. Nothing comes from the internet: every file is inside the
//! program, and it is shown by the WebView2 that Windows brings along.
//!
//! `silence --check` opens the game, waits until its main menu is there and leaves. CI uses it.
#![windows_subsystem = "windows"]

use include_dir::{Dir, include_dir};
use std::borrow::Cow;
use std::path::PathBuf;
use std::time::{Duration, Instant};
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::window::{Fullscreen, WindowBuilder};
use wry::http::{Request, Response, header};
use wry::{WebContext, WebViewBuilder, WebViewBuilderExtWindows};

static GAME: Dir = include_dir!("$CARGO_MANIFEST_DIR/../../dist");

/// The offline copy is of no use here, and F11 is ours.
const FIRST: &str = r#"
delete Navigator.prototype.serviceWorker;
addEventListener("keydown", (e) => {
  if (e.key !== "F11") return;
  e.preventDefault();
  if (!e.repeat) window.ipc.postMessage("full");
}, true);
addEventListener("error", (e) => window.ipc.postMessage("wrong " + e.message));
addEventListener("DOMContentLoaded", () => {
  const look = setInterval(() => {
    const menu = document.getElementById("title");
    if (!menu || menu.hidden || ![...menu.querySelectorAll("button")].some((b) => b.offsetWidth)) return;
    clearInterval(look);
    window.ipc.postMessage("ready");
  }, 250);
});
"#;
/// So that the music starts by itself, and the faster graphics card of a laptop is used.
const BROWSER: &str = "--autoplay-policy=no-user-gesture-required --ignore-gpu-blocklist \
     --force_high_performance_gpu --disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection";

enum Wish {
    Full,
    Ready,
    Wrong(String),
}

fn kind(path: &str) -> &'static str {
    match path.rsplit('.').next().unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "json" | "webmanifest" => "application/json",
        "wasm" => "application/wasm",
        "webp" => "image/webp",
        "png" => "image/png",
        "svg" => "image/svg+xml",
        "mp3" => "audio/mpeg",
        "woff2" => "font/woff2",
        _ => "application/octet-stream",
    }
}

fn file(request: &Request<Vec<u8>>) -> Response<Cow<'static, [u8]>> {
    let path = request.uri().path().trim_start_matches('/');
    let path = if path.is_empty() { "index.html" } else { path };
    let found = GAME.get_file(path);
    let body = found.map_or(&[][..], |f| f.contents());
    Response::builder()
        .status(if found.is_some() { 200 } else { 404 })
        .header(header::CONTENT_TYPE, kind(path))
        .body(Cow::Borrowed(body))
        .expect("nothing in it can be wrong")
}

/// Where progress and settings are kept: they stay when the game is updated.
fn home() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|p| PathBuf::from(p).join("Silence").join("data"))
}

fn run(check: bool) -> Result<(), Box<dyn std::error::Error>> {
    let events = EventLoopBuilder::<Wish>::with_user_event().build();
    let window = WindowBuilder::new()
        .with_title("Silence")
        .with_inner_size(tao::dpi::LogicalSize::new(1280.0, 720.0))
        .with_min_inner_size(tao::dpi::LogicalSize::new(640.0, 360.0))
        .with_maximized(!check)
        .with_window_icon(icon())
        .build(&events)?;
    let wishes = events.create_proxy();
    let mut kept = WebContext::new(home());
    let _view = WebViewBuilder::new_with_web_context(&mut kept)
        .with_custom_protocol("silence".into(), |_, request| file(&request))
        .with_url("silence://localhost/")
        .with_background_color((20, 19, 28, 255))
        .with_additional_browser_args(BROWSER)
        .with_initialization_script(FIRST)
        .with_ipc_handler(move |message| {
            let _ = wishes.send_event(match message.body().as_str() {
                "full" => Wish::Full,
                "ready" => Wish::Ready,
                other => Wish::Wrong(other.into()),
            });
        })
        .build(&window)?;
    let began = Instant::now();
    events.run(move |event, _, flow| {
        *flow = match check {
            true => ControlFlow::WaitUntil(Instant::now() + Duration::from_secs(1)),
            false => ControlFlow::Wait,
        };
        match event {
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => {
                *flow = ControlFlow::Exit;
            }
            Event::UserEvent(Wish::Full) => {
                let full = window.fullscreen().is_none().then_some(Fullscreen::Borderless(None));
                window.set_fullscreen(full);
            }
            Event::UserEvent(Wish::Ready) if check => *flow = ControlFlow::Exit,
            Event::UserEvent(Wish::Wrong(what)) if check => {
                let _ = std::fs::write("silence-check.txt", what);
                *flow = ControlFlow::ExitWithCode(2);
            }
            _ if check && began.elapsed() > Duration::from_secs(240) => {
                *flow = ControlFlow::ExitWithCode(3);
            }
            _ => {}
        }
    })
}

fn icon() -> Option<tao::window::Icon> {
    use tao::platform::windows::IconExtWindows;
    // The same one that the program itself has.
    tao::window::Icon::from_resource(1, None).ok()
}

fn main() {
    let check = std::env::args().any(|a| a == "--check");
    if let Err(e) = run(check) {
        let about = format!("Silence could not open its window.\r\n\r\n{e}\r\n\r\nIt needs the Microsoft Edge WebView2 Runtime, which Windows 10 and 11 usually have.");
        let path = std::env::temp_dir().join("silence-error.txt");
        if std::fs::write(&path, about).is_ok() && !check {
            let _ = std::process::Command::new("notepad.exe").arg(path).spawn();
        }
        std::process::exit(1);
    }
}
