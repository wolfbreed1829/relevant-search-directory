use leptos::prelude::*;

#[component]
pub fn Icon(name: &'static str) -> impl IntoView {
    let paths = match name {
        "arrow" => r#"<path d="M4 12h15m-6-6 6 6-6 6"/>"#,
        "compass" => r#"<circle cx="12" cy="12" r="9"/><path d="m16 8-2.5 5.5L8 16l2.5-5.5z"/>"#,
        "globe" => {
            r#"<circle cx="12" cy="12" r="9"/><ellipse cx="12" cy="12" rx="4" ry="9"/><path d="M3 12h18m-16-5h14M5 17h14"/>"#
        }
        "pin" => {
            r#"<path d="M19 10c0 5-7 11-7 11S5 15 5 10a7 7 0 1 1 14 0Z"/><circle cx="12" cy="10" r="2.5"/>"#
        }
        "clock" => r#"<circle cx="12" cy="12" r="9"/><path d="M12 6v6l4 2"/>"#,
        "wallet" => {
            r#"<rect x="3" y="6" width="18" height="14" rx="2"/><path d="M3.3 7 17 3v3m4 5h-5v4h5"/>"#
        }
        "store" => {
            r#"<path d="M3 10h18l-2.7-6H5.7L3 10Zm1 0v2a2.6 2.6 0 0 0 5 0 3 3 0 0 0 6 0 2.6 2.6 0 0 0 5 0v-2M5 15v5h14v-5m-9 5v-5h4v5"/>"#
        }
        "team" => {
            r#"<circle cx="9" cy="8" r="3"/><path d="M2.5 20v-2a6.5 6.5 0 0 1 13 0v2m0-15a3 3 0 0 1 0 6m2 3a5.5 5.5 0 0 1 4 5v1"/>"#
        }
        "chart" => r#"<path d="M4 4v16h17M8 16v-4m5 4V8m5 8V5"/>"#,
        "evidence" => r#"<path d="M14 3H5v18h14V8l-5-5Zm0 0v5h5M8 12h7m-7 4h5"/>"#,
        "print" => r#"<path d="M7 8V3h10v5M7 17H4V9h16v8h-3"/><path d="M7 14h10v7H7zM17 11h.1"/>"#,
        "external" => r#"<path d="M14 4h6v6m0-6-9 9m-1-7H5v13h13v-5"/>"#,
        "play" => {
            r#"<path d="M7 4.8a.7.7 0 0 1 1-.6l11 7.1a.8.8 0 0 1 0 1.4l-11 7.1a.7.7 0 0 1-1-.6Z" fill="currentColor" stroke="none"/>"#
        }
        "grid" => {
            r#"<rect x="3.5" y="3.5" width="6.5" height="6.5" rx="1"/><rect x="14" y="3.5" width="6.5" height="6.5" rx="1"/><rect x="3.5" y="14" width="6.5" height="6.5" rx="1"/><rect x="14" y="14" width="6.5" height="6.5" rx="1"/>"#
        }
        "map" => r#"<path d="m3 5 6-2 6 3 6-2v15l-6 2-6-3-6 2V5Zm6-2v15m6-12v15"/>"#,
        "share" => {
            r#"<path d="m9 15 6-6m-5 5-1.8 1.8a3.6 3.6 0 0 1-5-5l4-4a3.6 3.6 0 0 1 5 0m-.4 3.4a3.6 3.6 0 0 0 5 0l3-3a3.6 3.6 0 0 0-5-5L13 4" transform="translate(0 2)"/>"#
        }
        "menu" => r#"<path d="M3 6h18M3 12h18M3 18h18"/>"#,
        "book" => {
            r#"<path d="M3 4h5c2 0 4 1 4 3 0-2 2-3 4-3h5v15h-5c-2 0-4 1-4 2-1-1-2-2-4-2H3V4Zm9 3v14"/>"#
        }
        "flag" => r#"<path d="M5 21V3m0 1c4-3 8 3 13 0v10c-5 3-9-3-13 0"/>"#,
        _ => r#"<circle cx="12" cy="12" r="8"/>"#,
    };
    view! { <svg class="icon" aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.65" stroke-linecap="round" stroke-linejoin="round" inner_html=paths></svg> }
}
