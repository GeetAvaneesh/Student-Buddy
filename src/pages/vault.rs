use yew::prelude::*;
use crate::components::navbar::Navbar;
use crate::utils::storage::{get_session_username, add_vault_entry, get_user_state, decrypt_vault_entry};
use web_sys::HtmlInputElement;

#[function_component(Vault)]
pub fn vault() -> Html {
    let username = get_session_username();
    let vault_pass = use_state(|| "".to_string());
    let secret = use_state(|| "".to_string());
    let entries = use_state(|| vec![]);

    // load number of entries placeholder (we need user password to fully decode)
    {
        let entries = entries.clone();
        let username = username.clone();
        use_effect_with(move |_| {
            if let Some(u) = username {
                // try to load outer blob if user session stored password in memory (not in this example)
                // We simply set placeholders so UI shows list length
            }
            || ()
        }, ());
    }

    let on_vault_input = {
        let vault_pass = vault_pass.clone();
        Callback::from(move |e: InputEvent| {
            let v = e.target_unchecked_into::<HtmlInputElement>().value();
            vault_pass.set(v);
        })
    };
    let on_secret_input = {
        let secret = secret.clone();
        Callback::from(move |e: InputEvent| {
            let v = e.target_unchecked_into::<HtmlInputElement>().value();
            secret.set(v);
        })
    };

    let on_add = {
        let vault_pass = vault_pass.clone();
        let secret = secret.clone();
        let username = username.clone();
        Callback::from(move |_| {
            if let Some(u) = username.clone() {
                // need user password: prompt
                if let Some(user_pw) = web_sys::window().unwrap().prompt_with_message("Enter your account password to confirm:").unwrap_or(None) {
                    match add_vault_entry(&u, &user_pw, &*vault_pass, &*secret) {
                        Ok(()) => {
                            web_sys::window().unwrap().alert_with_message("Added & encrypted").ok();
                        }
                        Err(e) => {
                            web_sys::window().unwrap().alert_with_message(&format!("Error: {}", e)).ok();
                        }
                    }
                }
            } else {
                web_sys::window().unwrap().alert_with_message("No session — login first").ok();
            }
        })
    };

    html! {
        <>
            <Navbar />
            <div class="p-6">
                <h1 class="text-2xl font-bold mb-4">{"Vault"}</h1>

                <div class="mb-4">
                    <input type="password" placeholder="Vault password" value={(*vault_pass).clone()} oninput={on_vault_input} class="border p-2 w-full mb-2" />
                    <input placeholder="Secret to store" value={(*secret).clone()} oninput={on_secret_input} class="border p-2 w-full mb-2" />
                    <button onclick={on_add} class="bg-green-600 text-white px-3 py-1 rounded">{"Add Secret"}</button>
                </div>

                <div>
                    <h3 class="font-semibold mb-2">{"Encrypted entries"}</h3>
                    <ul class="list-disc ml-6">
                        { for entries.iter().map(|e| html!{ <li>{ e.clone() }</li> }) }
                    </ul>
                </div>
            </div>
        </>
    }
}

