use yew::prelude::*;
use crate::components::navbar::Navbar;
use crate::utils::storage::{get_user_state, get_session_username};

#[function_component(Eisenhower)]
pub fn eisenhower() -> Html {
    let username = get_session_username();
    // minimal: show layout grid of 4 quadrants, actual tasks loaded from state if available
    let tasks = use_state(|| vec![]);
    {
        let tasks = tasks.clone();
        if let Some(u) = username {
            // for a nicer UX, you might keep the user's decrypted state in memory
            // here we skip that and show mock/placeholder
            tasks.set(vec![
                ("Urgent & Important", vec!["Assignment".to_string()]),
                ("Not Urgent & Important", vec!["Read"].to_string()),
            ]);
        }
    }

    html! {
        <>
            <Navbar />
            <div class="p-6">
                <h1 class="text-2xl font-bold mb-4">{"Eisenhower Matrix"}</h1>
                <div class="grid grid-cols-2 gap-4">
                    <div class="p-4 border rounded">{"Urgent & Important"}</div>
                    <div class="p-4 border rounded">{"Urgent & Not Important"}</div>
                    <div class="p-4 border rounded">{"Not Urgent & Important"}</div>
                    <div class="p-4 border rounded">{"Not Urgent & Not Important"}</div>
                </div>
            </div>
        </>
    }
}

