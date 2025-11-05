use yew::prelude::*;
use crate::components::navbar::Navbar;
use crate::utils::storage::{get_session_username, change_user_password, set_user_preferences, get_user_preferences};
use web_sys::HtmlInputElement;

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub struct Prefs {
    pub show_seconds: bool,
}

#[function_component(Profile)]
pub fn profile() -> Html {
    let prefs = get_user_preferences().unwrap_or_default();
    let show_seconds = use_state(|| prefs.show_seconds);
    let new_password = use_state(|| "".to_string());

    let on_toggle = {
        let show_seconds = show_seconds.clone();
        Callback::from(move |_| show_seconds.set(!*show_seconds))
    };

    let on_set_pref = {
        let show_seconds = show_seconds.clone();
        Callback::from(move |_| {
            let p = Prefs { show_seconds: *show_seconds };
            set_user_preferences(&p);
            web_sys::window().unwrap().alert_with_message("Preferences saved").ok();
        })
    };

    let on_pass_input = {
        let new_password = new_password.clone();
        Callback::from(move |e: InputEvent| {
            let v = e.target_unchecked_into::<HtmlInputElement>().value();
            new_password.set(v);
        })
    };

    let on_change_pw = {
        let new_password = new_password.clone();
        Callback::from(move |_| {
            if let Some(username) = get_session_username() {
                let pw = (*new_password).clone();
                if pw.is_empty() {
                    web_sys::window().unwrap().alert_with_message("Password empty").ok();
                    return;
                }
                match change_user_password(&username, &pw) {
                    Ok(()) => web_sys::window().unwrap().alert_with_message("Password changed").ok(),
                    Err(e) => web_sys::window().unwrap().alert_with_message(&format!("Failed: {}", e)).ok(),
                }
            }
        })
    };

    html! {
        <>
            <Navbar />
            <div class="p-6">
                <h1 class="text-2xl font-bold mb-4">{"Profile & Preferences"}</h1>
                <div class="mb-4">
                    <label class="mr-2">{"Show seconds in clock"}</label>
                    <button onclick={on_toggle.clone()} class="px-3 py-1 border rounded">{ if *show_seconds { "On" } else { "Off" } }</button>
                    <button onclick={on_set_pref} class="ml-2 px-3 py-1 bg-blue-600 text-white rounded">{"Save Prefs"}</button>
                </div>

                <div class="mb-4">
                    <h3 class="font-semibold">{"Change password"}</h3>
                    <input type="password" placeholder="New password" oninput={on_pass_input} class="border p-2 w-full mb-2" />
                    <button onclick={on_change_pw} class="bg-green-600 text-white px-3 py-1 rounded">{"Change Password"}</button>
                </div>
            </div>
        </>
    }
}

