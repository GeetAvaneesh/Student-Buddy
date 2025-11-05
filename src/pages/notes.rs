use yew::prelude::*;
use crate::components::navbar::Navbar;

#[function_component(Notes)]
pub fn notes() -> Html {
    html! {
        <>
            <Navbar />
            <div class="p-6">
                <h1 class="text-2xl font-bold mb-4">{"Notes"}</h1>
                <p>{"All notes for the user — editable list (to be implemented)"}</p>
            </div>
        </>
    }
}

