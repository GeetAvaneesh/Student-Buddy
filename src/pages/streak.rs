use yew::prelude::*;
use crate::components::navbar::Navbar;

#[function_component(Streak)]
pub fn streak() -> Html {
    html! {
        <>
            <Navbar />
            <main class="pt-16 p-6">
                <h1 class="text-2xl font-bold mb-4">{ "Streak Tracker" }</h1>
                <p>{ "Track your habits or consistency streaks here." }</p>
            </main>
        </>
    }
}

