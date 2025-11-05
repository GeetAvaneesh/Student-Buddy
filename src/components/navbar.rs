use yew::prelude::*;
use yew_router::prelude::*;
use crate::routes::AppRoute;

#[function_component(Navbar)]
pub fn navbar() -> Html {
    let navigator = use_navigator().unwrap();

    let go_to = {
        let navigator = navigator.clone();
        move |route: AppRoute| {
            navigator.push(&route);
        }
    };

    html! {
        <nav class="fixed top-0 left-0 right-0 bg-gray-900 text-white flex justify-between items-center px-6 py-3 shadow-lg z-50">
            <div class="flex items-center space-x-4">
                // Vault button (always visible except login/dashboard/vault)
                <button onclick={Callback::from({
                    let go_to = go_to.clone();
                    move |_| go_to(AppRoute::Vault)
                })} class="flex items-center space-x-2 hover:text-yellow-400 transition">
                    <i class="fa-solid fa-vault"></i>
                    <span>{ "Vault" }</span>
                </button>

                // Dashboard shortcut
                <button onclick={Callback::from({
                    let go_to = go_to.clone();
                    move |_| go_to(AppRoute::Dashboard)
                })} class="hover:text-blue-400 transition">
                    <i class="fa-solid fa-gauge-high"></i>
                </button>
            </div>

            <div class="flex items-center space-x-6">
                <button onclick={Callback::from({
                    let go_to = go_to.clone();
                    move |_| go_to(AppRoute::Notes)
                })} class="hover:text-blue-400 transition">{ "Notes" }</button>

                <button onclick={Callback::from({
                    let go_to = go_to.clone();
                    move |_| go_to(AppRoute::Eisenhower)
                })} class="hover:text-blue-400 transition">{ "Eisenhower" }</button>

                <button onclick={Callback::from({
                    let go_to = go_to.clone();
                    move |_| go_to(AppRoute::Reminders)
                })} class="hover:text-blue-400 transition">{ "Reminders" }</button>

                <button onclick={Callback::from({
                    let go_to = go_to.clone();
                    move |_| go_to(AppRoute::Streak)
                })} class="hover:text-blue-400 transition">{ "Streak" }</button>

                // Profile button
                <button onclick={Callback::from({
                    let go_to = go_to.clone();
                    move |_| go_to(AppRoute::Profile)
                })} class="hover:text-green-400 transition">
                    <i class="fa-solid fa-user"></i>
                </button>
            </div>
        </nav>
    }
}

