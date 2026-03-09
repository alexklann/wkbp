use crate::api;
use crate::cache;
use crate::config;
use std::sync::mpsc;
use std::time::Duration;
use tray_icon::{
    TrayIconBuilder,
    menu::{Menu, MenuEvent, MenuItem},
};
use winit::{
    event_loop::{ControlFlow, EventLoop},
    platform::macos::EventLoopBuilderExtMacOS,
};

pub fn run_tray(config: config::Config) {
    let event_loop = EventLoop::builder()
        .with_activation_policy(winit::platform::macos::ActivationPolicy::Accessory)
        .build()
        .unwrap();

    let refresh = MenuItem::new("Refresh", true, None);
    let quit = MenuItem::new("Quit", true, None);
    let menu = Menu::new();
    menu.append(&refresh).unwrap();
    menu.append(&quit).unwrap();

    let tray = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_tooltip("WKBP")
        .with_title("漢: … | 文: …")
        .build()
        .unwrap();

    let (tx, rx) = mpsc::channel::<String>();
    let (force_tx, force_rx) = mpsc::channel::<()>();

    std::thread::spawn(move || {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async move {
            loop {
                let client = reqwest::Client::builder()
                    .cookie_store(true)
                    .redirect(reqwest::redirect::Policy::none())
                    .build()
                    .unwrap();

                let new_title = {
                    let token = match cache::load_token() {
                        Some(cached) => cached,
                        None => {
                            match api::bunpro::get_bunpro_token(
                                &client,
                                &config.bunpro_email,
                                &config.bunpro_password,
                            )
                            .await
                            {
                                Ok(fresh) => {
                                    cache::save_token(&fresh, 4 * 3600);
                                    fresh
                                }
                                Err(_) => {
                                    let _ = tx.send(String::from("漢: ? | 文: ?"));
                                    tokio::time::sleep(Duration::from_secs(300)).await;
                                    continue;
                                }
                            }
                        }
                    };

                    let (bp, wk) = tokio::join!(
                        api::bunpro::get_bunpro_reviews(token),
                        api::wanikani::get_wanikani_reviews(&config.wanikani_api_key)
                    );

                    let wk_data = wk.unwrap_or_default();
                    let bp_data = bp.unwrap_or_default();
                    format!(
                        "漢: {} | 文: {}",
                        wk_data.total_count,
                        bp_data.total_due_grammar + bp_data.total_due_vocab
                    )
                };

                let _ = tx.send(new_title);

                tokio::select! {
                    _ = tokio::time::sleep(Duration::from_secs(900)) => {},
                    _ = async { while force_rx.try_recv().is_err() {
                        tokio::time::sleep(Duration::from_millis(100)).await;
                    }} => {},
                }
            }
        });
    });

    let quit_id = quit.id().clone();
    let refresh_id = refresh.id().clone();

    event_loop
        .run(move |_event, event_loop| {
            event_loop.set_control_flow(ControlFlow::Wait);

            if let Ok(new_title) = rx.try_recv() {
                tray.set_title(Some(new_title));
            }

            if let Ok(event) = MenuEvent::receiver().try_recv() {
                if event.id == quit_id {
                    std::process::exit(0);
                }
                if event.id == refresh_id {
                    tray.set_title(Some(String::from("漢: … | 文: …")));
                    let _ = force_tx.send(());
                }
            }
        })
        .unwrap();
}
