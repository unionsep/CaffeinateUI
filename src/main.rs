use muda::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use smappservice_rs::{AppService, ServiceStatus, ServiceType};
use std::process::{Child, Command};
use tao::{
    event::{Event, StartCause},
    event_loop::{ControlFlow, EventLoop},
    platform::macos::{ActivationPolicy, EventLoopExtMacOS},
};
use tray_icon::{
    Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent, menu::MenuEvent,
};

const MENU_BAR_OFF_PNG: &[u8] = include_bytes!("../resources/MenuBarIcon-off@2x.png");
const MENU_BAR_ON_PNG: &[u8] = include_bytes!("../resources/MenuBarIcon-on@2x.png");

fn load_icon(png: &[u8]) -> Icon {
    let rgba = image::load_from_memory(png)
        .expect("Failed to load menu bar icon")
        .into_rgba8();
    let (width, height) = rgba.dimensions();

    Icon::from_rgba_with_scale(rgba.into_raw(), width, height, 2.0).unwrap()
}

fn main() {
    #[cfg(target_os = "macos")]
    request_notification_permission();

    let mut event_loop = EventLoop::new();
    event_loop.set_activation_policy(ActivationPolicy::Accessory);

    let login_service = AppService::new(ServiceType::MainApp);
    let is_registered = login_service.status() == ServiceStatus::Enabled;

    // macOS ではアイコンをメインスレッドで作る
    let menu = Menu::new();
    let start_item = MenuItem::new("Start", false, None);
    let stop_item = MenuItem::new("Stop", true, None);
    let launch_at_login = CheckMenuItem::new("Launch at Login", true, is_registered, None);
    let quit_item = MenuItem::new("Quit Caffeinate UI", true, None);

    menu.append(&start_item).unwrap();
    menu.append(&stop_item).unwrap();
    menu.append(&PredefinedMenuItem::separator()).unwrap();
    menu.append(&launch_at_login).unwrap();
    menu.append(&PredefinedMenuItem::separator()).unwrap();
    menu.append(&quit_item).unwrap();

    let tray = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_tooltip("Caffeinate UI")
        .with_icon_templated(load_icon(MENU_BAR_ON_PNG))
        .with_menu_on_left_click(false)
        .build()
        .unwrap();

    let start_id = start_item.id().clone();
    let stop_id = stop_item.id().clone();
    let quit_id = quit_item.id().clone();
    let launch_at_login_id = launch_at_login.id().clone();
    let mut is_on = true;
    let mut caffeinate = Some(start_caffeinate().expect("caffeinate failed")); // 起動時はON

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::NewEvents(StartCause::Init) => {
                println!("Caffeinate UI started");
            }
            Event::MainEventsCleared => {
                if let Ok(event) = TrayIconEvent::receiver().try_recv() {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        toggle_caffeinate(
                            &mut is_on,
                            &mut caffeinate,
                            &start_item,
                            &stop_item,
                            &tray,
                        );
                    }
                }
                if let Ok(event) = MenuEvent::receiver().try_recv() {
                    if event.id == launch_at_login_id {
                        let result = match login_service.status() {
                            ServiceStatus::Enabled => login_service.unregister(),
                            _ => login_service.register(),
                        };

                        if let Err(error) = result {
                            eprintln!("Failed to update Launch at Login: {error}");
                        }

                        let is_registered = login_service.status() == ServiceStatus::Enabled;
                        launch_at_login.set_checked(is_registered);
                    } else if (event.id == start_id && !is_on) || (event.id == stop_id && is_on) {
                        toggle_caffeinate(
                            &mut is_on,
                            &mut caffeinate,
                            &start_item,
                            &stop_item,
                            &tray,
                        );
                    } else if event.id == quit_id {
                        stop_caffeinate(&mut caffeinate);
                        *control_flow = ControlFlow::Exit;
                    }
                }
            }
            _ => {}
        }
    });
}

fn start_caffeinate() -> std::io::Result<Child> {
    Command::new("/usr/bin/caffeinate")
        .args(["-d", "-i"])
        .spawn()
}

fn stop_caffeinate(caffeinate: &mut Option<Child>) {
    if let Some(mut child) = caffeinate.take() {
        let _ = child.kill();
        let _ = child.wait();
    }
}

fn toggle_caffeinate(
    is_on: &mut bool,
    caffeinate: &mut Option<Child>,
    start_item: &MenuItem,
    stop_item: &MenuItem,
    tray: &TrayIcon,
) {
    *is_on = !*is_on;

    if *is_on {
        *caffeinate = Some(start_caffeinate().expect("caffeinate failed"));
    } else {
        stop_caffeinate(caffeinate);
    }

    start_item.set_enabled(!*is_on);
    stop_item.set_enabled(*is_on);

    let icon_png = if *is_on {
        MENU_BAR_ON_PNG
    } else {
        MENU_BAR_OFF_PNG
    };

    tray.set_icon_templated(Some(load_icon(icon_png))).unwrap();
    show_notification(*is_on)
}

#[cfg(target_os = "macos")]
fn show_notification(is_on: bool) {
    use mac_usernotifications::{Notification, blocking};

    let message = if is_on { "Stay up!" } else { "Turn in" };

    if let Err(error) = blocking::send(
        Notification::new()
            .title("Caffeinate UI")
            .message(message)
            .default_sound(),
    ) {
        eprintln!("Failed to send notification: {error}");
    }
}

#[cfg(target_os = "macos")]
fn request_notification_permission() {
    use mac_usernotifications::blocking;

    if let Err(error) = blocking::request_auth() {
        eprintln!("Failed to request notification permission: {error}");
    }
}

#[cfg(not(target_os = "macos"))]
fn show_notification(_is_on: bool) {}
