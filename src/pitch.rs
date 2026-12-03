use crate::finance::{assumptions, base_summary, usd};
use crate::icons::Icon;
use crate::merchant_example::MerchantExample;
use crate::overview::{GlobalMap, MARKET_COUNT};
use leptos::prelude::*;

#[component]
fn CapitalPreview() -> impl IntoView {
    let plan = base_summary();
    let uses = [
        ("First 90 days", plan.pilot_spend, "first"),
        ("Months 4–12", plan.total_spend - plan.pilot_spend, "later"),
        ("Cash reserve", plan.reserve, "reserve"),
    ];
    let total = plan.total_spend + plan.reserve;
    view! {
        <section class="pitch-capital" aria-labelledby="pitch-capital-title">
            <div class="pitch-capital-main">
                <span class="pitch-label">"Use of funds / Base plan"</span>
                <h2 id="pitch-capital-title">"What the capital buys"</h2>
                <p>{format!("A proposed US-based team would run a 12-month test. The base plan assigns {} to operations and {} to reserve, with zero customer collections assumed.",usd(plan.total_spend),usd(plan.reserve))}</p>
                <div class="pitch-allocation-bar" aria-hidden="true">
                    {uses.into_iter().map(|(_,n,class)| view!{<i class=class style=format!("width:{}%",if total>0.0 {100.0*n/total} else {0.0})></i>}).collect_view()}
                </div>
                <dl class="pitch-allocations">{uses.into_iter().map(|(label,n,class)| view!{
                    <div><dt><i class=class></i>{label}</dt><dd>{usd(n)}</dd></div>
                }).collect_view()}</dl>
                <a class="pitch-text-link" href="#/capital-plan">"Inspect the monthly budget"<Icon name="arrow"/></a>
            </div>
            <div class="pitch-decision">
                <span class="pitch-label">"Day 90 / Miami"</span>
                <h3>"What earns a second market?"</h3>
                <ul><li><b>"Listing quality"</b><span>"Can a homeowner reach a plumber who serves their address?"</span></li>
                    <li><b>"Customer demand"</b><span>"Which searches lead to qualified calls, quotes and booked work?"</span></li>
                    <li><b>"Merchant value"</b><span>"What does an inquiry cost, and do eligible paying merchants renew?"</span></li></ul>
                <a class="pitch-text-link" href="#/miami-pilot">"See the pilot decision"<Icon name="arrow"/></a>
            </div>
        </section>
    }
}

#[component]
pub fn InvestorPitch(#[prop(default = false)] investor: bool) -> impl IntoView {
    let cfg = assumptions();
    let cap = usd(cfg.investment_cap);
    let pilot = usd(base_summary().pilot_spend);
    let months = cfg.free_listing_months;
    let recipient = crate::sections::configured_recipient();
    view! {
        <div class="wrap pitch-page">
            <section class="pitch-hero" aria-labelledby="pitch-title">
                <div class="pitch-hero-copy">
                    <span class="pitch-label pitch-edition">"Relevant Search Directory / Investment atlas"</span>
                    <h1 id="pitch-title">{if investor {"Local search,"} else {"Who can take"}}<br/><em>{if investor {"city by city."} else {"the job?"}}</em></h1>
                    <p>{if investor {
                        format!("The first test starts with Miami plumbers. Can homeowners reach someone who serves their address, and do those calls turn into booked work? A proposed {pilot}, 90-day pilot within a {cap} investment cap would give the US-based team evidence for choosing its next city.")
                    } else {
                        "A Miami homeowner with a leaking pipe needs a plumber who serves their block and answers the phone. Relevant Search Directory would put that information in one place.".to_owned()
                    }}</p>
                    <div class="pitch-actions">
                        <a class="pitch-primary" href=if investor {"#/miami-pilot"} else {"#/guide/product-model"}>{if investor {"Explore the Miami pilot"} else {"Follow the investment case"}}<Icon name="arrow"/></a>
                        {if investor {
                            view!{<a class="pitch-secondary" href="#/brief"><Icon name="book"/>"Read the brief"</a>}.into_any()
                        } else {
                            view!{<a class="pitch-secondary" href="#/atlas"><Icon name="map"/>"Enter the atlas"</a>}.into_any()
                        }}
                    </div>
                    {investor.then(||view!{<a class="pitch-hero-contact" href="#/markets">"Explore the global market plans"<Icon name="arrow"/></a>})}
                </div>
                <figure class="pitch-photo">
                    <img src="assets/miami-service.webp" fetchpriority="high" alt="Illustration of a plumber checking a phone beside a service van in South Florida at dusk."/>
                    <figcaption><span><Icon name="pin"/>"Miami, Florida"</span><small>"Proposed plumbing pilot · Illustration"</small></figcaption>
                </figure>
            </section>
            <nav class="pitch-facts" aria-label="Investment case at a glance">
                <a href="#/funding-request"><span>"Total investment cap"</span><b>{cap}</b></a>
                <a href="#/miami-pilot"><span>"First pilot review"</span><b>"90 "<small>"days"</small></b></a>
                <a href="#/product-model"><span>"Free basic listings"</span><b>{months}<small>" months"</small></b></a>
                <a href="#/markets"><span>"Country plans"</span><b>{MARKET_COUNT}<small>" markets"</small></b></a>
            </nav>
            <MerchantExample/>
            <aside class="pitch-local-source" aria-labelledby="pitch-local-title">
                <div class="pitch-local-number"><span class="pitch-label">"Miami-Dade County"</span><strong>"870"</strong></div>
                <div class="pitch-local-context"><h2 id="pitch-local-title">"A starting point for merchant recruitment"</h2>
                    <p>"In Q2 2026, the U.S. Bureau of Labor Statistics counted 870 private establishments in Miami-Dade’s residential plumbing, heating and air-conditioning trade group. The pilot would verify which businesses handle plumbing calls in the target neighborhoods and want a listing."</p>
                    <a class="pitch-text-link" href="https://data.bls.gov/cew/data/api/2026/2/area/12086.csv" target="_blank" rel="noopener noreferrer">"BLS county data · Industry 238221 (CSV)"<Icon name="external"/></a>
                </div>
            </aside>
            <CapitalPreview/>
            <section class="pitch-world" aria-labelledby="pitch-world-title">
                <div class="pitch-world-copy"><span class="pitch-label">"Expansion plan"</span>
                    <h2 id="pitch-world-title">"Where could the model repeat?"</h2>
                    <p>"The US and Canada form the first wave. Nine more countries have city-level test plans. The founder in India would use the Miami results to decide where a US-based team should spend next."</p>
                    <p class="pitch-world-example">{if investor {
                        "For AC repair in Dubai or Cairo, a local reviewer would check which districts a technician serves. For air-con servicing in Tampines, Singapore, the team would verify the blocks served before paying for traffic."
                    } else {
                        "In Dubai, the proposed test is AC repair. In Singapore, it is air-con servicing in Tampines. Each test begins by finding operators who serve the area and respond to an inquiry."
                    }}</p>
                    <a class="pitch-text-link" href="#/atlas"><Icon name="map"/>"Explore the six-district atlas"</a>
                </div>
                <GlobalMap/>
            </section>
            <section class="pitch-close" aria-labelledby="pitch-close-title">
                <div><span class="pitch-label">"Investor discussion"</span><h2 id="pitch-close-title">{if investor {"Review the pilot with Thomas."} else {"Review the Miami pilot with the founder."}}</h2>
                <p>{if investor {
                    "Would you have 20 minutes to discuss the Miami budget with Thomas and the evidence you would want before funding a second city?"
                } else {
                    "Start with the 90-day budget, the merchant offer and the evidence you would need before funding a second city."
                }}</p></div>
                <div class="pitch-close-actions"><a class="pitch-primary" href="#/conversation">"Start the conversation"<Icon name="arrow"/></a>
                {recipient.map(|address|{
                    let href=format!("mailto:{address}?subject=Relevant%20Search%20Directory%20investor%20discussion");
                    view!{<a class="pitch-text-link pitch-email" href=href>{address}</a>}
                })}
                <a class="pitch-text-link" href="assets/investor-brief.pdf" download="Relevant-Search-Directory-Investor-Brief.pdf"><Icon name="book"/>"Download the two-page brief"</a>
                <a class="pitch-text-link" href="#/refer"><Icon name="share"/>"Refer an investor"</a></div>
            </section>
        </div>
    }
}
