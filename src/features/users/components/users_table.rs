use crate::core::client::ApiError;
use crate::core::ui::table::{ErrorsInRow, LoadingInRow};
use crate::core::valuables::YesNo;
use crate::features::users::dto::UserPage;
use leptos::prelude::*;
use leptos_router::components::A;

#[component]
pub fn UsersTable(users_resource: LocalResource<Result<Vec<UserPage>, ApiError>>) -> impl IntoView {
    view! {
        <div class="relative overflow-x-auto rounded-b-lg border border-blue-100">
            <table class="w-full text-sm text-left text-blue-950">
                <thead class="text-xs uppercase bg-gray-50">
                    <tr>
                        <th scope="col" class="px-6 py-3">Username</th>
                        <th scope="col" class="px-6 py-3">Name</th>
                        <th scope="col" class="px-6 py-3">Email</th>
                        <th scope="col" class="px-6 py-3">Disabled</th>
                    </tr>
                </thead>

                <tbody>
                    <Suspense
                        fallback=move || view! {
                            <LoadingInRow colspan="4" label="Loading users..." />
                        }>
                        <ErrorBoundary
                            fallback=|errs| view!{ <ErrorsInRow errs=errs /> }>
                            { move || {
                                Suspend::new(async move {
                                    users_resource.await.map(|users| {
                                        view! {
                                            <UsersInRows users=users />
                                        }
                                    })
                                })
                            }}
                        </ErrorBoundary>
                    </Suspense>
                </tbody>
            </table>
        </div>
    }
}

#[component]
pub fn UsersInRows(users: Vec<UserPage>) -> impl IntoView {
    view! {
        { users.into_iter()
            .map(|user| {
                view! { <UserInRow user=user /> }
            })
            .collect_view()
        }
    }
}

#[component]
pub fn UserInRow(user: UserPage) -> impl IntoView {
    view! {
        <tr class="bg-white border-b border-blue-100 hover:bg-gray-50">
            <td class="px-6 py-4">
                <A href=format!("/users/{}", user.id) attr:class="font-medium hover:underline">
                    {user.username}
                </A>
            </td>
            <td class="px-6 py-4">
                {user.name}
            </td>
            <td class="px-6 py-4">
                {user.email}
            </td>
            <td class="px-6 py-4">{YesNo(user.disabled).to_string()}</td>
        </tr>
    }
}
