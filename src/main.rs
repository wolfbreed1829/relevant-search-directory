mod atlas;
mod conversation;
mod finance;
mod icons;
mod merchant_example;
mod overview;
mod pitch;
mod playbook;
mod referral;
mod sections;

use icons::Icon;
use leptos::prelude::*;
use wasm_bindgen::{JsCast, closure::Closure};

const GUIDE: [(&str, &str); 5] = [
    ("product-model", "Explore the product model"),
    ("miami-pilot", "Follow a Miami customer"),
    ("capital-plan", "Inspect the pilot budget"),
    ("economics", "Test the economics"),
    ("funding-request", "Review the funding request"),
];

fn hash_path() -> String {
    let hash = window().location().hash().unwrap_or_default();
    hash.trim_start_matches('#').trim_matches('/').to_owned()
}

fn page_title(slug: &str) -> &str {
    match slug {
        "" | "overview" => "Overview",
        "atlas" => "District atlas",
        "economics" => "Unit economics",
        "brief" => "Investor brief",
        "investor" => "Investor introduction",
        "refer" => "Refer an investor",
        "conversation" => "Investor discussion",
        "funding-request" => "Funding request",
        _ => overview::DISTRICTS
            .iter()
            .find(|d| d.slug == slug)
            .map(|d| d.title)
            .unwrap_or("Page unavailable"),
    }
}

#[component]
fn Brand() -> impl IntoView {
    view! {<a class="brand" href="#/" aria-label="Relevant Search Directory overview"><img src="assets/search-mark.svg" alt=""/><span><b>"Relevant "<em>"Search"</em></b><small>"Directory"</small></span></a>}
}

async fn copy_url(url: &str) -> bool {
    let navigator = window().navigator();
    if !window().is_secure_context()
        || !wasm_bindgen::JsValue::from(navigator.clipboard()).is_truthy()
    {
        return false;
    }
    wasm_bindgen_futures::JsFuture::from(navigator.clipboard().write_text(url))
        .await
        .is_ok()
}

#[component]
fn ShareLink() -> impl IntoView {
    let status = RwSignal::new(String::new());
    let share = move |_| {
        let url = window().location().href().unwrap_or_default();
        wasm_bindgen_futures::spawn_local(async move {
            let result = copy_url(&url).await;
            if result {
                status.set("Link copied".to_owned())
            } else {
                status.set(url)
            }
        });
    };
    view! { <div class="header-share"><button class="copy-link" aria-label="Copy page link" title="Copy page link" on:click=share><Icon name="share"/><span>"Copy link"</span></button><span role="status">{move || status.get()}</span></div> }
}

#[component]
fn Header(slug: Memo<String>, still: RwSignal<bool>) -> impl IntoView {
    let open = RwSignal::new(false);
    Effect::new(move |_| {
        slug.track();
        open.set(false);
    });
    let nav = [
        ("atlas", "Atlas"),
        ("product-model", "Product"),
        ("miami-pilot", "Pilot"),
        ("markets", "Markets"),
        ("growth-team", "Team"),
        ("capital-plan", "Capital plan"),
        ("economics", "Economics"),
        ("evidence", "Evidence"),
    ];
    view! {<header class="site-header"><div class="wrap header-row"><Brand/>
    <nav id="top-nav" class="top-nav" class:expanded=move||open.get() aria-label="Main navigation">
        {nav.into_iter().enumerate().map(|(i,(s,label))|view!{
            <a href=format!("#/{s}") on:click=move |_|open.set(false) aria-current=move || if slug.get()==s {Some("page")}else{None}>
                <small aria-hidden="true">{format!("{:02}",i+1)}</small>{label}
            </a>
        }).collect_view()}
    </nav><div class="nav-actions">
        <button class="motion-toggle" on:click=move |_|still.update(|s|*s=!*s) title=move||if still.get(){"Enable map motion"}else{"Pause map motion"} aria-label="Pause map motion" aria-pressed=move||still.get().to_string()>
            {move||if still.get(){view!{<Icon name="play"/>}.into_any()}else{view!{<svg class="icon" aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6"><path d="M2 10c4-7 6 6 10 0s6 5 10-1M2 15c4-7 6 6 10 0s6 5 10-1"/></svg>}.into_any()}}
        </button>
        <ShareLink/>
        <button class="menu-toggle" aria-controls="top-nav" aria-label="Toggle navigation" aria-expanded=move || open.get().to_string() on:click=move |_|open.update(|b|*b=!*b)><Icon name="menu"/></button>
    </div></div></header>}
}

#[component]
fn GuideNav(index: usize, #[prop(default = false)] bottom: bool) -> impl IntoView {
    let (next, label) = GUIDE
        .get(index + 1)
        .copied()
        .unwrap_or(("conversation", "Prepare an investor discussion"));
    let url = if index + 1 == GUIDE.len() {
        format!("#/{next}")
    } else {
        format!("#/guide/{next}")
    };
    if bottom {
        view!{<div class="guide-bottom"><div><small>"Guided investment case"</small><h3>{if index+1==GUIDE.len(){"Discuss the funding decision"}else{"Continue the investment case"}}</h3></div><a class="button gold" href=url>{label}</a></div>}.into_any()
    } else {
        view!{<section class="guide-strip" aria-label="Guided investment case"><div class="wrap guide-inner"><div class="guide-current"><Icon name="play"/><span>"Investment case"<small>{format!("Step {} of {}",index+1,GUIDE.len())}</small></span></div>
        <nav class="guide-dots" aria-label="Guided journey steps">{GUIDE.iter().enumerate().map(|(i,(s,t))|view!{<a href=format!("#/guide/{s}") class:done=i<index class:current=i==index aria-current=if i==index {Some("step")} else {None} aria-label=format!("Step {}: {}",i+1,t) title=*t></a>}).collect_view()}</nav>
        <div class="guide-controls">{(index>0).then(||view!{<a href=format!("#/guide/{}",GUIDE[index-1].0)>"Back"</a>})}<a class="guide-next" href=url>{if index+1==GUIDE.len(){"Discuss the pilot"}else{"Next step"}}</a></div></div></section>}.into_any()
    }
}

#[component]
fn DetailBar(title: String) -> impl IntoView {
    view! {<div class="detail-bar"><nav aria-label="Breadcrumb"><a href="#/">"Overview"</a><span aria-hidden="true">"/"</span><a href="#/atlas">"District atlas"</a><span aria-hidden="true">"/"</span><span>{title}</span></nav><a class="brief-shortcut" href="#/brief"><Icon name="book"/>"Investor brief"</a></div>}
}

#[component]
fn App() -> impl IntoView {
    finance::provide_finance_state();
    let reduce = window()
        .match_media("(prefers-reduced-motion: reduce)")
        .ok()
        .flatten()
        .is_some_and(|m| m.matches());
    let still = RwSignal::new(reduce);
    let path = RwSignal::new(hash_path());
    let handler = Closure::<dyn FnMut()>::new(move || {
        let next = hash_path();
        let in_place = path.with_untracked(|prev| {
            let section = prev.split('/').next();
            matches!(section, Some("atlas" | "markets")) && section == next.split('/').next()
        });
        if !in_place {
            // Commit any focused editor while its route and reactive signals still exist.
            if let Some(el) = document()
                .get_element_by_id("main-content")
                .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
            {
                let _ = el.focus();
            }
        }
        path.set(next);
        if !in_place {
            request_animation_frame(|| window().scroll_to_with_x_and_y(0.0, 0.0));
        }
    });
    window()
        .add_event_listener_with_callback("hashchange", handler.as_ref().unchecked_ref())
        .expect("hash route listener");
    handler.forget();
    let slug = Memo::new(move |_| {
        let p = path.get();
        p.strip_prefix("guide/")
            .unwrap_or(&p)
            .split('/')
            .next()
            .unwrap_or("")
            .to_string()
    });
    let guide = Memo::new(move |_| {
        let p = path.get();
        p.strip_prefix("guide/")
            .and_then(|s| GUIDE.iter().position(|(key, _)| *key == s))
    });
    Effect::new(move |_| {
        document().set_title(&format!(
            "{} · Relevant Search Directory Investment Atlas",
            page_title(&slug.get())
        ))
    });
    view! {<div class="atlas-shell" class:still=move||still.get()><a class="skip-link" href="#main-content" on:click=move|e|{e.prevent_default();if let Some(el)=document().get_element_by_id("main-content").and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok()){let _=el.focus();}}>"Skip to content"</a><Header slug=slug still=still/>
    {move||guide.get().map(|i|view!{<GuideNav index=i/>})}
    <main id="main-content" tabindex="-1">{move||{let s=slug.get();
        if s.is_empty()||s=="overview"||s=="investor"{
            let investor=s=="investor";
            return view!{<pitch::InvestorPitch investor=investor/>}.into_any()
        }
        if s=="atlas"{let selected=Signal::derive(move || path.get().split('/').nth(1).unwrap_or("product-model").to_owned());return view!{<div class="wrap atlas-frame"><atlas::Atlas selected_slug=selected/></div>}.into_any()}
        let title=page_title(&s).to_string();
        let content=match s.as_str(){
            "product-model"=>view!{<sections::ProductModel/>}.into_any(),
            "miami-pilot"=>view!{<sections::MiamiPilot/>}.into_any(),
            "markets"=>{
                let market=Signal::derive(move || path.get().split('/').nth(1).unwrap_or("us").to_owned());
                view!{<Show when=move||overview::has_market(&market.get()) fallback=||view!{
                    <section class="request-panel"><h1>"Market plan unavailable"</h1><p>"Explore the current country plans and local business tests."</p><a class="button gold" href="#/markets">"View current markets"</a></section>
                }><sections::Markets market=market/><playbook::Playbook market=market/></Show>}.into_any()
            },
            "growth-team"=>view!{<sections::GrowthTeam/>}.into_any(),
            "capital-plan"=>view!{<finance::CapitalPlan/>}.into_any(),
            "economics"=>view!{<finance::Economics/>}.into_any(),
            "funding-request"=>view!{<overview::FundingRequest/>}.into_any(),
            "evidence"=>view!{<sections::Evidence/>}.into_any(),
            "conversation"=>view!{<conversation::InvestorConversation/>}.into_any(),
            "refer"=>view!{<referral::Referral/>}.into_any(),
            "brief"=>view!{<sections::InvestorBrief/>}.into_any(),
            _=>view!{<section><h1>"This atlas section is unavailable"</h1><a class="text-link" href="#/">"Return to the overview"</a></section>}.into_any(),
        };
        view!{<div class="wrap detail-wrap"><DetailBar title=title/>{content}
            {move||guide.get().map(|i|view!{<GuideNav index=i bottom=true/>})}</div>}.into_any()
    }}</main>
    <footer class="site-footer"><div class="wrap footer-inner"><span>"Relevant Search Directory Investment Atlas"</span><nav aria-label="Investor resources"><a href="#/economics">"Economics"</a><a href="#/funding-request">"Funding request"</a><a href="#/evidence">"Sources & assumptions"</a><a href="#/brief">"Investor brief"</a><a href="#/conversation">"Investor discussion"</a><a href="#/refer">"Refer an investor"</a></nav></div></footer></div>}
}

fn main() {
    std::panic::set_hook(Box::new(|info| leptos::logging::error!("{info}")));
    wasm_bindgen_futures::spawn_local(async {
        match finance::load_runtime_assumptions().await {
            Ok(()) => leptos::mount::mount_to_body(App),
            Err(reason) => leptos::mount::mount_to_body(move || {
                view! {
                    <main class="wrap load-error" role="alert"><h1>"The atlas could not load its financial assumptions."</h1>
                    <p>{reason}</p><button class="button plain" on:click=move |_|{let _ = window().location().reload();}>"Reload atlas"</button></main>
                }
            }),
        }
    });
}
