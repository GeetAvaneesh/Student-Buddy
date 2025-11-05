use yew::prelude::*;
use yew_router::prelude::*;
use crate::routes::AppRoute;
use crate::utils::storage::{register_user, authenticate_user, set_session_username};
use web_sys::HtmlInputElement;

#[function_component(Login)]
pub fn login() -> Html {
    let navigator = use_navigator().unwrap();

    let username = use_state(|| "".to_string());
    let password = use_state(|| "".to_string());
    let register_mode = use_state(|| false);

    let on_user_input = {
        let username = username.clone();
        Callback::from(move |e: InputEvent| {
            let val = e.target_unchecked_into::<HtmlInputElement>().value();
            username.set(val);
        })
    };
    let on_pass_input = {
        let password = password.clone();
        Callback::from(move |e: InputEvent| {
            let val = e.target_unchecked_into::<HtmlInputElement>().value();
            password.set(val);
        })
    };

    let on_submit = {
        let username = username.clone();
        let password = password.clone();
        let register_mode = register_mode.clone();
        let navigator = navigator.clone();
        Callback::from(move |e: FocusEvent| {
            e.prevent_default();
            let u = (*username).clone();
            let p = (*password).clone();
            if u.is_empty() || p.is_empty() {
                web_sys::window().unwrap().alert_with_message("Username & password required").ok();
                return;
            }
            if *register_mode {
                match register_user(&u, &p) {
                    Ok(()) => {
                        web_sys::window().unwrap().alert_with_message("Registered. Please login.").ok();
                        register_mode.set(false);
                    }
                    Err(err) => {
                        web_sys::window().unwrap().alert_with_message(&format!("Register failed: {}", err)).ok();
                    }
                }
            } else {
                if authenticate_user(&u, &p) {
                    // set session
                    set_session_username(&u);
                    navigator.push(&AppRoute::Dashboard);
                } else {
                    web_sys::window().unwrap().alert_with_message("Invalid credentials").ok();
                }
            }
        })
    };

    let toggle = {
        let register_mode = register_mode.clone();
        Callback::from(move |_| register_mode.set(!*register_mode))
    };

    html! {
        <div class="h-screen flex items-center justify-center bg-gray-100">
            <form class="bg-white p-6 rounded shadow w-80" onsubmit={on_submit}>
                <h2 class="text-lg font-bold mb-4">{ if *register_mode { "Register" } else { "Login" } }</h2>
                <input placeholder="Username" value={(*username).clone()} oninput={on_user_input} class="w-full mb-3 p-2 border rounded" />
                <input type="password" placeholder="Password" value={(*password).clone()} oninput={on_pass_input} class="w-full mb-3 p-2 border rounded" />
                <button type="submit" class="w-full bg-blue-600 text-white p-2 rounded mb-2">{ if *register_mode { "Register" } else { "Login" } }</button>
                <button type="button" onclick={toggle} class="w-full p-2 border rounded">{ if *register_mode { "Back to Login" } else { "Create account" } }</button>
            </form>
        </div>
    }
}

