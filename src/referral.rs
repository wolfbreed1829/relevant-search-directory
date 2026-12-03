use crate::finance::{assumptions, base_summary, usd};
use crate::icons::Icon;
use crate::sections::configured_recipient;
use leptos::prelude::*;

// Invitations created in a local preview need a remotely accessible destination.
const HOSTED_ATLAS: &str = "https://wolfbreed1829.github.io/relevant-search-directory/";
const INTRODUCTION: &str = include_str!("investor-introduction.txt");

pub(crate) fn invitation_url() -> String {
    let location = window().location();
    let hostname = location.hostname().unwrap_or_default();
    if matches!(location.protocol().as_deref(), Ok("https:"))
        && !matches!(hostname.as_str(), "localhost" | "127.0.0.1" | "[::1]")
        && let Ok(url) = location.href()
    {
        return format!(
            "{}#/investor",
            url.split(['?', '#']).next().unwrap_or(HOSTED_ATLAS)
        );
    }
    format!("{HOSTED_ATLAS}#/investor")
}

#[component]
pub fn Referral() -> impl IntoView {
    let url = invitation_url();
    let status = RwSignal::new("");
    let copy_target = url.clone();
    let copy = move |_| {
        let target = copy_target.clone();
        wasm_bindgen_futures::spawn_local(async move {
            status.set(if crate::copy_url(&target).await {
                "Investor link copied."
            } else {
                "Select the investor link above and copy it."
            });
        });
    };
    let document_url = url.trim_end_matches("#/investor");
    let directory = document_url
        .rsplit_once('/')
        .map_or(document_url, |(dir, _)| dir);
    let brief_url = format!("{directory}/assets/investor-brief.pdf");
    let model = assumptions();
    let pilot_spend = usd(base_summary().pilot_spend);
    let subject = format!("Relevant Search Directory | A {pilot_spend} pilot with Miami plumbers");
    let free_months = match model.free_listing_months {
        1 => "one month".to_owned(),
        6 => "six months".to_owned(),
        months => format!("{months} months"),
    };
    let contact = configured_recipient();
    let founder = if contact.is_some() {
        "Thomas"
    } else {
        "the founder"
    };
    let body = INTRODUCTION
        .replace("{pilot_spend}", &pilot_spend)
        .replace("{investment_cap}", &usd(model.investment_cap))
        .replace("{package_price}", &usd(model.website_package_price))
        .replace("{free_months}", &free_months)
        .replace("{founder}", founder)
        .replace("{contact}", contact.as_deref().unwrap_or_default())
        .replace("{investor_url}", &url)
        .replace("{brief_url}", &brief_url)
        .trim_end()
        .lines()
        .collect::<Vec<_>>()
        .join("\r\n");
    let encode = |s: &str| String::from(web_sys::js_sys::encode_uri_component(s));
    let email = format!(
        "mailto:?subject={}&body={}",
        encode(&subject),
        encode(&body)
    );
    view! {
        <article class="request-panel share-page">
            <div class="section-kicker">"Investor referral"</div><h1>"Share the atlas with an investor"</h1>
            <p class="request-lead">"Send an introduction to the proposed business, its first pilot and the capital model. Your investor can explore the atlas or open the two-page brief."</p>
            <div class="referral-box"><label for="investor-url">"Investor introduction link"</label>
                <input id="investor-url" type="url" readonly value=url spellcheck="false"/>
                <div class="referral-actions"><button class="button gold" on:click=copy><Icon name="share"/>"Copy investor link"</button>
                <a class="button plain" href=email>"Open email draft"<Icon name="external"/></a>
                <a class="button plain" href="assets/investor-introduction.eml" download="investor-introduction.eml">"Download email with brief attached"</a></div>
                <p role="status" aria-live="polite" class="share-feedback">{move || status.get()}</p>
            </div>
            <div class="referral-related"><a href="#/investor">"Preview investor introduction"</a><a href="assets/investor-brief.pdf" download="Relevant-Search-Directory-Investor-Brief.pdf">"Download investor brief (PDF)"</a></div>
        </article>
    }
}
