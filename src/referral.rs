use crate::finance::{assumptions, base_summary, usd};
use crate::icons::Icon;
use crate::overview::MARKET_COUNT;
use leptos::prelude::*;

// Invitations created in a local preview need a remotely accessible destination.
const HOSTED_ATLAS: &str =
    "https://wolfbreed1829.github.io/relevant-search-directory/";

fn invitation_url() -> String {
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
    let subject = "An introduction to Relevant Search Directory";
    let body = format!(
        "I thought you might be interested in Relevant Search Directory. Its investment cap is {}. The atlas covers the Miami pilot, {} months of free business listings, optional paid services and plans for {MARKET_COUNT} markets.\n\nExplore the investor introduction here:\n{url}",
        usd(assumptions().investment_cap),
        assumptions().free_listing_months
    );
    let encode = |s: &str| String::from(web_sys::js_sys::encode_uri_component(s));
    let email = format!("mailto:?subject={}&body={}", encode(subject), encode(&body));
    view! {
        <article class="request-panel share-page">
            <div class="section-kicker">"Investor referral"</div><h1>"Share the atlas with an investor"</h1>
            <p class="request-lead">"Send an introduction to the proposed business, its first pilot and the capital model. Your investor can explore the atlas or open the two-page brief."</p>
            <div class="referral-box"><label for="investor-url">"Investor introduction link"</label>
                <input id="investor-url" type="url" readonly value=url spellcheck="false"/>
                <div class="referral-actions"><button class="button gold" on:click=copy><Icon name="share"/>"Copy investor link"</button>
                <a class="button plain" href=email>"Open email draft"<Icon name="external"/></a></div>
                <p role="status" aria-live="polite" class="share-feedback">{move || status.get()}</p>
            </div>
            <div class="referral-related"><a href="#/investor">"Preview investor introduction"</a><a href="assets/investor-brief.pdf" download="Relevant-Search-Directory-Investor-Brief.pdf">"Download investor brief (PDF)"</a></div>
        </article>
    }
}

#[component]
pub fn InvestorIntroduction() -> impl IntoView {
    let base = base_summary();
    let price = usd(assumptions().website_package_price);
    view! {
        <article class="request-panel share-page">
            <div class="section-kicker">"Investor introduction"</div><h1>"Relevant Search Directory"</h1>
            <p class="request-lead">"The founder is seeking capital for a US-based team to build a local search directory. The Miami pilot would connect homeowners with available plumbers and measure verified listings, qualified inquiries and merchant responses."</p>
            <div class="request-facts">
                <div><h2>"Merchant offer"</h2><p>{format!("Basic business listings are free in launch months 1–{}. Merchants can buy sponsored placement or the separate {price}/month website and active marketing package at any rank. Both are optional from launch.",assumptions().free_listing_months)}</p></div>
                <div><h2>"Total investment cap"</h2><p>{format!("The founder has capped the raise at {}. The illustrative 12-month base plan allocates {} to operations and {} to its cash reserve.",usd(assumptions().investment_cap),usd(base.total_spend),usd(base.reserve))}</p></div>
                <div><h2>"Expansion decision"</h2><p>{format!("{MARKET_COUNT} country plans define local tests. Listing participation, qualified inquiries and renewals from paying merchants help decide which city to fund next.")}</p></div>
            </div>
            <div class="referral-actions"><a class="button gold" href="#/guide/product-model"><Icon name="play"/>"Follow the investment case"</a>
                <a class="button plain" href="#/brief"><Icon name="book"/>"Read the investor brief"</a></div>
        </article>
    }
}
