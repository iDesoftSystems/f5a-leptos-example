use leptos::prelude::*;

#[component]
pub fn LoadingInRow(
    colspan: &'static str,
    #[prop(default = "Loading...")] label: &'static str,
) -> impl IntoView {
    view! {
        <tr>
            <td colspan=colspan class="px-6 py-4 font-medium">{label}</td>
        </tr>
    }
}
