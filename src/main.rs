use dioxus::prelude::*;
use gloo_timers::future::TimeoutFuture;

fn main() {
    launch(app);
}

fn app() -> Element {
    rsx! {
        div { style: "font-family: sans-serif; padding: 20px;",
            h1 { "Suspense Demo" }

            SuspenseBoundary {
                fallback: |_| rsx! {
                    div { style: "padding: 20px; color: red;", "Loading user profiles..." }
                },

                UserProfile { name: "Ada", delay_ms: 500 }
            }

            SuspenseBoundary {
                fallback: |_| rsx! {
                    div { style: "padding: 20px; color: green;", "Loading user profiles..." }
                },

                UserProfile { name: "Linus", delay_ms: 1500 }
            
            }

            SuspenseBoundary {
                fallback: |_| rsx! {
                    div { style: "padding: 20px; color: orange;", "Loading user profiles..." }
                },

                UserProfile { name: "Grace", delay_ms: 2500 }
            
            }
        }
    }
}

#[component]
fn UserProfile(name: &'static str, delay_ms: u32) -> Element {
    let user = use_resource(move || async move {
        TimeoutFuture::new(delay_ms).await;
        format!("User {name} loaded after {delay_ms}ms")
    })
    .suspend()?; // suspends until ready

    rsx! {
        div { style: "padding: 10px; border: 3px solid #f00; margin-bottom: 8px;", "{user.read()}" }
    }
}
