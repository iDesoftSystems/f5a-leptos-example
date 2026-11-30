use leptos::prelude::*;

#[component]
pub fn ErrorsInRow(errs: ArcRwSignal<Errors>) -> impl IntoView {
    view! {
        {move || errs.get()
            .into_iter()
            .map(|(_, e)| view! {<ErrorInRow colspan="2" label=e.to_string() />})
            .collect::<Vec<_>>()
        }
    }
}

#[component]
pub fn ErrorInRow(colspan: &'static str, label: String) -> impl IntoView {
    view! {
        <tr>
            <td colspan=colspan class="px-6 py-4 font-medium text-red-700">{label}</td>
        </tr>
    }
}
