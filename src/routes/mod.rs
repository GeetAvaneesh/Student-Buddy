use yew::prelude::*;
use yew_router::prelude::*;

use crate::components::protected_route::ProtectedRoute;
use crate::pages::{
    dashboard::Dashboard,
    login::Login,
    notes::Notes,
    eisenhower::Eisenhower,
    reminders::Reminders,
    streak::Streak,
    vault::Vault,
    profile::Profile,
};

#[derive(Clone, Routable, PartialEq)]
pub enum AppRoute {
    #[at("/")]
    Login,
    #[at("/dashboard")]
    Dashboard,
    #[at("/notes")]
    Notes,
    #[at("/eisenhower")]
    Eisenhower,
    #[at("/reminders")]
    Reminders,
    #[at("/streak")]
    Streak,
    #[at("/vault")]
    Vault,
    #[at("/profile")]
    Profile,
}

pub fn switch(route: AppRoute) -> Html {
    match route {
        AppRoute::Login => html! { <Login /> },

        AppRoute::Dashboard => html! {
            <ProtectedRoute>
                <Dashboard />
            </ProtectedRoute>
        },

        AppRoute::Notes => html! {
            <ProtectedRoute>
                <Notes />
            </ProtectedRoute>
        },

        AppRoute::Eisenhower => html! {
            <ProtectedRoute>
                <Eisenhower />
            </ProtectedRoute>
        },

        AppRoute::Reminders => html! {
            <ProtectedRoute>
                <Reminders />
            </ProtectedRoute>
        },
        AppRoute::Streak => html! { 
            <ProtectedRoute>
                <Streak />
            </ProtectedRoute> 
        },

        AppRoute::Vault => html! {
            <ProtectedRoute>
                <Vault />
            </ProtectedRoute>
        },

        AppRoute::Profile => html! {
            <ProtectedRoute>
                <Profile />
            </ProtectedRoute>
        },
    }
}

