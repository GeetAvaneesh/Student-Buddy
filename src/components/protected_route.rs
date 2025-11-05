use yew::prelude::*;
use yew_router::prelude::*;
use crate::routes::AppRoute;
use crate::utils::storage::is_logged_in;

#[derive(Properties, PartialEq)]
pub struct ProtectedRouteProps {
    #[prop_or_default]
    pub children: Children,
}

#[function_component(ProtectedRoute)]
pub fn protected_route(props: &ProtectedRouteProps) -> Html {
    let navigator = use_navigator().unwrap();

    if !is_logged_in() {
        navigator.push(&AppRoute::Login);
        return html! { <div class="text-center mt-10 text-gray-500">{ "Redirecting to login..." }</div> };
    }

    html! { for props.children.iter() }
}

