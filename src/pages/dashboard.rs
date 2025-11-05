use yew::prelude::*;
use yew_router::prelude::*;
use crate::routes::AppRoute;
use crate::components::navbar::Navbar;
use crate::utils::storage::get_user_preferences;
use chrono::{Local, Timelike, Datelike};

#[function_component(Dashboard)]
pub fn dashboard() -> Html {
    let navigator = use_navigator().unwrap();

    let prefs = get_user_preferences().unwrap_or_default();
    // time format preference example: "24:hh:mm:ss" or "12"
    let show_seconds = prefs.show_seconds;

    // time state
    let now = use_state(|| Local::now());
    {
        let now = now.clone();
        // update every second via setInterval: in Yew wasm there is no background thread;
        // but we can use gloo_timers::callback::Interval
        let interval = gloo_timers::callback::Interval::new(1000, move || {
            now.set(Local::now());
        });
        use_effect_with(move |_| {
            // keep interval alive
            || drop(interval)
        }, ());
    }

    // click handlers to route to pages
    let goto = |r: AppRoute| {
        let nav = navigator.clone();
        Callback::from(move |_| nav.push(&r))
    };

    // Non-scrollable root style: full viewport, centered grid panels
    html! {
        <div class="h-screen w-screen overflow-hidden flex flex-col">
            // no navbar here per spec (Dashboard and Login are the only pages without navbar)
            <main class="flex-1 flex items-center justify-center bg-gradient-to-r from-indigo-50 to-pink-50">
                <div class="max-w-5xl w-full grid grid-cols-3 gap-6 p-8">
                    // Left column: Vault quick-access (but per spec vault not shown on Dashboard)
                    <div class="col-span-1 bg-white rounded shadow p-4 flex flex-col justify-between">
                        <div>
                            <h3 class="text-lg font-semibold">{ "Vault" }</h3>
                            <p class="text-sm text-gray-600">{"Secure area — click to open"} </p>
                        </div>
                        <button onclick={goto(AppRoute::Vault)} class="mt-4 bg-gray-900 text-white px-3 py-2 rounded">{"Open Vault"}</button>
                    </div>

                    // Center: big clock & date
                    <div class="col-span-1 bg-white rounded shadow p-6 flex flex-col items-center justify-center">
                        <div class="text-6xl font-mono">
                            {
                                if show_seconds {
                                    format!("{:02}:{:02}:{:02}", now.hour(), now.minute(), now.second())
                                } else {
                                    format!("{:02}:{:02}", now.hour(), now.minute())
                                }
                            }
                        </div>
                        <div class="mt-3 text-center">
                            <div class="text-xl font-semibold">{ now.format("%A, %B %e, %Y").to_string() }</div>
                        </div>
                    </div>

                    // Right column: quick links and read-only small visualizations
                    <div class="col-span-1 grid gap-4">
                        <div onclick={goto(AppRoute::Eisenhower)} class="bg-white p-4 rounded shadow cursor-pointer">
                            <h4 class="font-semibold">{"Eisenhower (quick view)"}</h4>
                            <p class="text-sm text-gray-600">{"Most urgent & important tasks preview"}</p>
                            // mock: two sample items
                            <ul class="mt-2 list-disc ml-5 text-sm">
                                <li>{"Finish assignment — due in 2h (Urgent & Important)"}</li>
                                <li>{"Read paper — due tomorrow (Not urgent & Important)"}</li>
                            </ul>
                        </div>

                        <div onclick={goto(AppRoute::Notes)} class="bg-white p-4 rounded shadow cursor-pointer">
                            <h4 class="font-semibold">{"Notes"}</h4>
                            <p class="text-sm text-gray-600">{"Open all notes"}</p>
                        </div>

                        <div onclick={goto(AppRoute::Reminders)} class="bg-white p-4 rounded shadow cursor-pointer">
                            <h4 class="font-semibold">{"Reminders"}</h4>
                            <p class="text-sm text-gray-600">{"Earliest deadlines first"}</p>
                        </div>

                        <div onclick={goto(AppRoute::StreakTracker)} class="bg-white p-4 rounded shadow cursor-pointer">
                            <h4 class="font-semibold">{"Streak Tracker"}</h4>
                            <p class="text-sm text-gray-600">{"Tap to see habits & streak slides"}</p>
                        </div>
                    </div>
                </div>
            </main>
        </div>
    }
}

