use leptos::task::spawn_local;
use leptos::prelude::*;
use wasm_bindgen::prelude::*;
use shared::{
    Monitor,
    count_up
};
use std::time::Duration;

use crate::api;

#[component]
pub fn App() -> impl IntoView {
    let (monitors, set_monitors) = signal(Vec::<Monitor>::new());
    let (input, set_input) = signal(String::new());
    let (error, set_error) = signal(None::<String>);

    let refresh = move || {
        spawn_local(async move {
            match api::fetch_monitors().await {
                Ok(list) => set_monitors.set(list),
                Err(message) => set_error.set(Some(message))
            }
        })
    };

    refresh();
    set_interval(refresh, Duration::from_secs(2));

    let add = move || {
        let url = input.get_untracked();
        if url.trim().is_empty() {
            return;
        }

        spawn_local(async move {
            match api::add_monitor(url).await {
                Ok(_) => {
                    set_input.set(String::new());
                    set_error.set(None);
                    refresh();
                }
                Err(message) => set_error.set(Some(message))
            }
        })
    };

    let remove = move |id: i64| {
        spawn_local(async move {
            match api::remove_monitor(id).await {
                Ok(()) => refresh(),
                Err(message) => set_error.set(Some(message))
            }
        })
    };

    view! {
        <main class="app">
            <header>
                <h1>"Pulse - Tauri"</h1>
                <span class="summary">
                    {
                        move || {
                            let list = monitors.get();
                            format!("{} / {} up", count_up(&list), list.len())
                        }
                    }
                </span>
            </header>

            <form on:submit=move |ev| {
                ev.prevent_default();
                add();
            }>
                <input
                    inputmode="url"
                    autocapitalize="off"
                    placeholder="https://example.com"
                    prop:value=input
                    on:input=move |ev| set_input.set(event_target_value(&ev))
                />

                <button type="submit">
                    "Add"
                </button>
            </form>

            {
                move || error.get().map(
                    |message| view! {
                        <p class="error">
                            "⚠️ "
                            {message}
                        </p>
                    }
                )
            }

            <ul>
                {
                    move || {
                        monitors
                        .get()
                        .into_iter()
                        .map(|monitor| monitor_view(monitor, remove))
                        .collect_view()
                    }
                }
            </ul>
        </main>
    }
}

fn monitor_view(monitor: Monitor, remove: impl Fn(i64) + Copy + 'static) -> impl IntoView {
    let status = monitor.status();
    let color = format!("#{:06x}%", status.color());
    let detail = format!("{} {}", status.label(), monitor.detail());
    let id = monitor.id;

    view! {
        <li class="monitor">
            <span class="dot" style:background-color=color>
            </span>

            <div class="info">
                <div class="url">
                    {monitor.url}
                </div>

                <div class="detail">
                    {detail}
                </div>
            </div>

            <button class="remove" on:click=move |_| remove(id)>
                "Remove"
            </button>
        </li>
    }
}
