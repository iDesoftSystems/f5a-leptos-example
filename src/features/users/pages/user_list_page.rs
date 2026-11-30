use crate::features::users;
use crate::features::users::components::UsersTable;
use leptos::prelude::*;
use leptos_router::params::Params;

#[derive(Params, PartialEq, Clone)]
pub struct UserListParams {
    q: Option<String>,
    page: Option<usize>,
}

#[component]
pub fn UserListPage() -> impl IntoView {
    let query_params = leptos_router::hooks::use_query::<UserListParams>();

    let search_page = Memo::new(move |_| {
        query_params
            .read()
            .as_ref()
            .ok()
            .and_then(|params| params.page)
            .unwrap_or_default()
    });

    let user_resource = LocalResource::new(move || {
        let page = search_page.get();

        users::service::fetch_users(page)
    });

    let on_go_to_create = move |_| {
        leptos_router::hooks::use_navigate()("/users/create", Default::default());
    };

    view! {
        <div class="flex flex-col gap-y-4">
            <div class="flex flex-row justify-between">
                <h1 class="text-2xl font-extrabold text-blue-950 dark:text-white">Users</h1>
                <button
                    on:click=on_go_to_create
                    class="bg-blue-950 text-white px-2 py-1.5 rounded-md cursor-pointer hover:bg-blue-800">
                    Create user
                </button>
            </div>

            <UsersTable users_resource=user_resource />

        </div>
    }
}
