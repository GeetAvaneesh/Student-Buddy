use yew::prelude::*;
use yew_router::prelude::*;
use crate::routes::{AppRoute, switch};
use crate::components::navbar::Navbar;

#[function_component(App)]
pub fn app() -> Html {
    html! {
        <BrowserRouter>
            <Navbar />
            <Switch<AppRoute> render={|route| switch(route)} />
        </BrowserRouter>
    }
}

