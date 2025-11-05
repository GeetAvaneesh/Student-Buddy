use yew::prelude::*;
use crate::components::navbar::Navbar;

#[function_component(Reminders)]
pub fn reminders() -> Html {
    html! {
        <>
            <Navbar />
            <div class="p-6">
                <h1 class="text-2xl font-bold mb-4">{"Reminders"}</h1>
                <p>{"List of reminders ordered by earliest deadline."}</p>
            </div>
        </>
    }
}

