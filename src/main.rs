use std::{env, path::Path};
use wry::{
  application::{
    dpi::LogicalSize,
    event::{ElementState, Event, KeyEvent, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    keyboard::{KeyCode, ModifiersState},
    window::WindowBuilder,
  },
  webview::WebViewBuilder,
};

fn main() -> wry::Result<()> {
  let args: Vec<String> = env::args().collect();

  let url = args
    .iter()
    .find(|arg| arg.starts_with("http://") || arg.starts_with("https://") || arg.starts_with("file://"))
    .map(|url| url.clone())
    .or_else(|| {
      args
        .iter()
        .find(|arg| {
          let path = Path::new(arg);
          path.exists()
        })
        .map(|path_arg| {
          let path = Path::new(path_arg);
          let canon_path = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
          if path.is_dir() {
            format!("file://{}/index.html", canon_path.display())
          } else {
            format!("file://{}", canon_path.display())
          }
        })
    })
    .unwrap_or_else(|| "http://localhost:3000".to_string());

  println!("Launching WebView on URL: {}", url);

  let event_loop = EventLoop::new();

  let window = WindowBuilder::new()
    .with_title(&format!("{} - Webrunner", url))
    .with_decorations(false)
    .with_transparent(false)
    .with_resizable(true)
    .with_inner_size(LogicalSize::new(800.0, 600.0))
    .build(&event_loop)?;

  let webview = WebViewBuilder::new(window)?
    .with_url(&url)?
    .with_devtools(true)
    .with_initialization_script(
      r#"
        document.documentElement.style.margin = '0';
        document.body.style.margin = '0';
        document.body.style.padding = '0';
        document.body.style.overflow = 'hidden';
        "#,
    )
    .build()?;

  // ⬇ simpan modifiers state
  let mut modifiers = ModifiersState::default();

  event_loop.run(move |event, _, control_flow| {
    //*control_flow = ControlFlow::Poll;
    *control_flow = ControlFlow::Wait;

    match event {
      // ⬇ update modifiers state
      Event::WindowEvent { event: WindowEvent::ModifiersChanged(state), .. } => modifiers = state,

      // ⬇ handle keyboard input
      Event::WindowEvent { event: WindowEvent::KeyboardInput { event, .. }, .. }
        if event.state == ElementState::Pressed =>
      {
        handle_key(&event, &webview, &modifiers, control_flow);
      }

      Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => *control_flow = ControlFlow::Exit,

      Event::WindowEvent {
        event: WindowEvent::CursorMoved { .. } | WindowEvent::Resized(..) | WindowEvent::Focused(true), // Saat difokuskan kembali
        ..
      } => {
        let _ = webview.evaluate_script("console.log('Mouse/resume trigger');");
      }

      _ => {}
    }
  });
}

fn handle_key(
  event: &KeyEvent,
  webview: &wry::webview::WebView,
  modifiers: &ModifiersState,
  control_flow: &mut ControlFlow,
) {
  match event.physical_key {
    KeyCode::F5 => {
      // Reload page
      let _ = webview.evaluate_script("location.reload()");
    }
    KeyCode::KeyR if modifiers.control_key() => {
      // Reload page
      let _ = webview.evaluate_script("location.reload()");
    }
    KeyCode::Escape => {
      // Exit
      *control_flow = ControlFlow::Exit;
    }
    KeyCode::ArrowLeft if modifiers.alt_key() => {
      // Previous page / Back
      let _ = webview.evaluate_script("window.history.back()");
    }
    KeyCode::ArrowRight if modifiers.alt_key() => {
      // Next page / Forward
      let _ = webview.evaluate_script("window.history.forward()");
    }
    KeyCode::KeyI if modifiers.control_key() && modifiers.shift_key() => {
      // Toggle Web Inspector
      // Doesn't work
      let _ = webview.evaluate_script(
        r#"
        if (window.WebInspector) {
            if (WebInspector.isVisible()) {
                WebInspector.hide();
            } else {
                WebInspector.show();
            }
        }
        "#,
      );
    }
    _ => {}
  }
}
