use crate::icons::Icon;
use crate::overview::{DISTRICTS, map_position};
use leptos::prelude::*;
use wasm_bindgen::{JsCast, JsValue};

struct DistrictNotes {
    point: (f64, f64),
    status: &'static str,
    purpose: &'static str,
    proof: &'static str,
}

const NOTES: [DistrictNotes; 6] = [
    DistrictNotes {
        point: (15.0, 73.0),
        status: "Proposed product model",
        purpose: "Businesses can list free in launch months 1–6. The proposed search page would help visitors find an available operator. Merchants can opt into sponsored placement or the website and marketing package during launch.",
        proof: "Verify which free listings receive qualified contacts. Record each optional paid purchase separately. The founder has yet to set a basic listing price or conversion policy for month 7.",
    },
    DistrictNotes {
        point: map_position(-80.1918, 25.7617),
        status: "Proposed pilot · Miami, Florida",
        purpose: "Use the first 90 days to verify Miami plumbers, trace homeowner inquiries and collect merchant responses. Track optional paid purchases alongside the free listing cohort.",
        proof: "At day 90, count verified listings, distinct attributed inquiries and merchant responses. Measure paid conversion from documented opt-ins and renewals among paying merchants whose term has elapsed.",
    },
    DistrictNotes {
        point: (87.0, 41.0),
        status: "Proposed expansion",
        purpose: "Start with the United States and Canada. Nine optional country studies include Egypt, where Cairo AC repair and Alexandria appliance repair each require local validation.",
        proof: "Use each worksheet to verify listings, local search demand and merchant responses. Before expanding paid placements, review sales, contribution and renewals among eligible paying merchants.",
    },
    DistrictNotes {
        point: (43.0, 15.0),
        status: "Proposed team",
        purpose: "The proposed US-based search and advertising team owns local SEO, paid campaigns and measurement. Local reviewers cover merchant hours in each market, with results sent to the founder in India.",
        proof: "The founder’s location is supplied. Obtain candidate quotes, contracts, work samples and a named owner for analytics and merchant callbacks.",
    },
    DistrictNotes {
        point: (46.0, 76.0),
        status: "Confirmed investment cap",
        purpose: "Allocate the total investment cap across US staffing, campaigns and local validation. The editable cash plan shows how far each scenario funds the pilot and its next decision.",
        proof: "The founder confirmed the total investment cap. Investment terms remain open. Reconcile each proposed spend line with dated quotes, opening cash and expected collections.",
    },
    DistrictNotes {
        point: (80.0, 77.0),
        status: "Source register",
        purpose: "Trace the commercial model, spending assumptions and market plans to the founder brief and source register. Use the checklist to identify the remaining diligence.",
        proof: "Pilot results, actual collections, founder credentials and investment terms require supporting records. Review the dated assumptions and the proposed measurement plan.",
    },
];

struct Connection(usize, usize, &'static str);

const HOMEOWNER: &[Connection] = &[
    Connection(0, 1, "A local listing gives a homeowner a contact path."),
    Connection(0, 2, "Local categories and language differ by market."),
    Connection(1, 4, "Acquisition costs determine what a test can buy."),
    Connection(1, 5, "A qualified contact needs an attributable source."),
    Connection(
        2,
        3,
        "Local reviewers check search terms and service areas.",
    ),
    Connection(3, 5, "Merchant callbacks establish service availability."),
];
const OPERATIONS: &[Connection] = &[
    Connection(
        0,
        3,
        "The listings specialist corrects duplicate records and stale hours.",
    ),
    Connection(
        1,
        3,
        "The acquisition specialist reconciles calls and quote requests.",
    ),
    Connection(1, 4, "The pilot runs against its monthly spending cap."),
    Connection(2, 4, "Each new country needs its own validation budget."),
    Connection(
        3,
        4,
        "Hiring dates and retainers drive the monthly cash plan.",
    ),
    Connection(
        3,
        5,
        "Named owners maintain source and verification records.",
    ),
];
const EVIDENCE: &[Connection] = &[
    Connection(
        0,
        5,
        "The proposed product flow needs a documented pilot test.",
    ),
    Connection(
        1,
        5,
        "Track free-listing traction and eligible paid renewals as distinct cohorts.",
    ),
    Connection(
        1,
        2,
        "A positive Miami cohort supports reviewing the next market.",
    ),
    Connection(2, 5, "Country-specific cohorts establish local demand."),
    Connection(
        3,
        5,
        "Staffing assumptions require real quotes and contracts.",
    ),
    Connection(4, 5, "Dated inputs support the funding calculation."),
];
const LAYERS: [(&str, &[Connection]); 3] = [
    ("Customer journey", HOMEOWNER),
    ("Operations", OPERATIONS),
    ("Evidence", EVIDENCE),
];

fn connections(index: usize, layer: usize) -> impl Iterator<Item = (usize, &'static str)> {
    LAYERS[layer]
        .1
        .iter()
        .filter_map(move |Connection(a, b, detail)| {
            if *a == index {
                Some((*b, *detail))
            } else if *b == index {
                Some((*a, *detail))
            } else {
                None
            }
        })
}

fn lookup(slug: &str) -> usize {
    DISTRICTS.iter().position(|d| d.slug == slug).unwrap_or(0)
}

fn focus_id(id: &str) {
    if let Some(element) = document()
        .get_element_by_id(id)
        .and_then(|el| el.dyn_into::<web_sys::HtmlElement>().ok())
    {
        let _ = element.focus();
    }
}

#[component]
pub fn Atlas(selected_slug: Signal<String>) -> impl IntoView {
    let selected = RwSignal::new(lookup(&selected_slug.get_untracked()));
    let layer = RwSignal::new(0usize);
    let tab = RwSignal::new(0usize);
    let lines = RwSignal::new(true);

    Effect::new(move |_| {
        selected.set(lookup(&selected_slug.get()));
        tab.set(0);
    });
    let activate = move |index: usize| {
        selected.set(index);
        tab.set(0);
        if let Ok(history) = window().history() {
            let url = format!("#/atlas/{}", DISTRICTS[index].slug);
            let _ = history.replace_state_with_url(&JsValue::NULL, "", Some(&url));
        }
    };
    let set_tab = move |index: usize| {
        tab.set(index);
        if index == 1 {
            lines.set(true);
        }
    };
    let district = move || &DISTRICTS[selected.get()];
    let notes = move || &NOTES[selected.get()];

    view! {
        <article class="system-atlas">
            <header class="system-intro">
                <div class="system-kicker"><Icon name="map"/>"Investment atlas"</div>
                <h1>"Explore the districts"</h1>
                <p>"Select a district to follow the customer journey, inspect operating connections or review the evidence."</p>
            </header>
            <div class="system-workspace">
                <section class="system-map" aria-label="Interactive investment district map">
                    <div class="system-mapbar"><strong><Icon name="compass"/>"District map"</strong><span>{format!("{} districts · {} focus markets", DISTRICTS.len(), crate::playbook::MARKET_COUNT)}</span></div>
                    <div class="system-layers" role="group" aria-label="Connection layer">
                        {LAYERS.iter().enumerate().map(|(i,(name,_))|view!{
                            <button type="button" aria-pressed=move || (layer.get()==i).to_string()
                                on:click=move |_| {layer.set(i); set_tab(1);}>{*name}</button>
                        }).collect_view()}
                        <button class="system-toggle-lines" type="button" aria-pressed=move || lines.get().to_string()
                            on:click=move |_| lines.update(|state|*state=!*state)>{move || if lines.get() { "Hide lines" } else { "Show lines" }}</button>
                    </div>
                    <div class="system-board">
                        <img src="assets/world-markets.webp" alt="World map with Miami marked on Florida’s south-east coast and five selectable investment topics"/>
                        <svg class="system-relations" viewBox="0 0 1000 500" preserveAspectRatio="none" fill="none" aria-hidden="true">
                            {move || {
                                let index=selected.get();
                                let (x,y)=NOTES[index].point;
                                let x1=x*10.0;
                                let y1=y*5.0;
                                let show=lines.get();
                                connections(index,layer.get()).filter(move |_|show).map(|(target,_)| {
                                    let (x,y)=NOTES[target].point;
                                    let x2=x*10.0;
                                    let y2=y*5.0;
                                    let bend=(x2-x1).abs().clamp(60.0,220.0)*0.22;
                                    let curve=format!("M {x1} {y1} Q {} {} {x2} {y2}",(x1+x2)*0.5,(y1+y2)*0.5-bend);
                                    view!{<g><path class="system-shadow" d=curve.clone()/><path class="system-connection" d=curve/></g>}
                                }).collect_view()
                            }}
                        </svg>
                        {DISTRICTS.iter().enumerate().map(|(i,d)| {
                            let (x,y)=NOTES[i].point;
                            view!{
                                <button class="system-node" type="button" style=format!("left:{x}%;top:{y}%")
                                    aria-label=format!("Select {}",d.title)
                                    class:pilot-location=d.slug=="miami-pilot"
                                    class:lower-topic=(y > 60.0)
                                    title=if d.slug=="miami-pilot" {"Miami, Florida · 25.7617° N, 80.1918° W"} else {"Investment topic"}
                                    aria-pressed=move || (selected.get()==i).to_string()
                                    class:linked=move || lines.get() && connections(selected.get(),layer.get()).any(|(target,_)| target==i)
                                    on:click=move |_| activate(i)>
                                    <span class="system-node-icon"><Icon name=d.icon/></span>
                                    <span class="system-node-caption">{d.title}</span>
                                </button>
                            }
                        }).collect_view()}
                    </div>
                    <div class="system-map-legend"><span><i class="pilot-key"></i>"Pilot location"</span><span><i class="topic-key"></i>"Investment topics"</span></div>
                    <details class="system-index">
                        <summary>"District index"</summary>
                        <ul aria-label="Keyboard-accessible district index">
                            {DISTRICTS.iter().enumerate().map(|(i,d)|view!{
                                <li><button type="button" aria-pressed=move || (selected.get()==i).to_string()
                                    on:click=move |_| activate(i)><Icon name=d.icon/>{d.title}</button></li>
                            }).collect_view()}
                        </ul>
                    </details>
                    <button type="button" class="system-read-selection"
                        on:click=move |_|focus_id("system-current")>"Inspect "{move || district().title}</button>
                </section>
                <aside class="system-inspector" aria-label="Selected district details">
                    <div class="system-inspector-label"><span>"District inspector"</span>{move || view!{<Icon name=district().icon/>}}</div>
                    <h2 id="system-current" tabindex="-1" aria-live="polite">{move || district().title}</h2>
                    <p class="system-status">{move || if district().slug == "capital-plan" {
                        format!("{} · {}", notes().status, crate::finance::usd(crate::finance::assumptions().investment_cap))
                    } else {
                        notes().status.to_owned()
                    }}</p>
                    <div class="system-tabs" role="tablist" aria-label="District information">
                        {["Purpose","Connections","Evidence"].into_iter().enumerate().map(|(i,label)|view!{
                            <button type="button" id=format!("district-tab-{i}") role="tab"
                                aria-controls="district-panel" aria-selected=move || (tab.get()==i).to_string()
                                tabindex=move || if tab.get()==i { "0" } else { "-1" }
                                on:click=move |_|set_tab(i)
                                on:keydown=move |ev|{
                                    let next=match ev.key().as_str() {
                                        "ArrowRight"=>(i+1)%3, "ArrowLeft"=>(i+2)%3, "Home"=>0, "End"=>2,_=>return
                                    };
                                    ev.prevent_default();
                                    set_tab(next);
                                    focus_id(&format!("district-tab-{next}"));
                                }>{label}</button>
                        }).collect_view()}
                    </div>
                    <div class="system-panel" id="district-panel" role="tabpanel" tabindex="0"
                        aria-labelledby=move || format!("district-tab-{}",tab.get())>
                        {move || match tab.get() {
                            0=>view!{<p>{notes().purpose}</p>}.into_any(),
                            1=>view!{
                                <h3>{LAYERS[layer.get()].0}</h3>
                                <ul class="system-links">
                                    {connections(selected.get(), layer.get()).map(|(target,detail)|view!{
                                        <li><button type="button" on:click=move |_| {
                                            activate(target);
                                            focus_id("system-current");
                                        }><span>{DISTRICTS[target].title}</span><small>{detail}</small></button></li>
                                    }).collect_view()}
                                </ul>
                            }.into_any(),
                            _=>view!{<p>{notes().proof}</p>}.into_any(),
                        }}
                    </div>
                    <a class="system-open" href=move || format!("#/{}",district().slug)>"Open "{move || district().title}</a>
                </aside>
            </div>
        </article>
    }
}
