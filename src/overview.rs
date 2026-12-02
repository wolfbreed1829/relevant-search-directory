use crate::finance::{assumptions, current_summary, usd};
use crate::icons::Icon;
use leptos::prelude::*;

pub struct District {
    pub slug: &'static str,
    pub title: &'static str,
    pub icon: &'static str,
}

pub const DISTRICTS: [District; 6] = [
    District {
        slug: "product-model",
        title: "Product Model",
        icon: "store",
    },
    District {
        slug: "miami-pilot",
        title: "Miami Pilot",
        icon: "pin",
    },
    District {
        slug: "markets",
        title: "Global Markets",
        icon: "globe",
    },
    District {
        slug: "growth-team",
        title: "Growth Team",
        icon: "team",
    },
    District {
        slug: "capital-plan",
        title: "Capital Plan",
        icon: "chart",
    },
    District {
        slug: "evidence",
        title: "Evidence",
        icon: "evidence",
    },
];

// Affine transform for the geographic raster. Its northern and southern edges are 85°N and 65°S.
pub(crate) const fn map_position(longitude: f64, latitude: f64) -> (f64, f64) {
    (
        (longitude + 180.0) * 100.0 / 360.0,
        (85.0 - latitude) * 100.0 / 150.0,
    )
}

struct Market {
    slug: &'static str,
    code: &'static str,
    country: &'static str,
    city: &'static str,
    position: (f64, f64),
}

const fn market(
    slug: &'static str,
    code: &'static str,
    country: &'static str,
    city: &'static str,
    lon: f64,
    lat: f64,
) -> Market {
    Market {
        slug,
        code,
        country,
        city,
        position: map_position(lon, lat),
    }
}

const MARKETS: [Market; 11] = [
    market("us", "US", "United States", "Miami", -80.1918, 25.7617),
    market("canada", "CA", "Canada", "Toronto", -79.3832, 43.6532),
    market("uk", "UK", "United Kingdom", "Manchester", -2.2426, 53.4808),
    market("germany", "DE", "Germany", "Hamburg", 9.9937, 53.5511),
    market(
        "uae",
        "AE",
        "United Arab Emirates",
        "Dubai",
        55.2708,
        25.2048,
    ),
    market(
        "saudi-arabia",
        "SA",
        "Saudi Arabia",
        "Riyadh",
        46.6753,
        24.7136,
    ),
    market("egypt", "EG", "Egypt", "Cairo", 31.2357, 30.0444),
    market("india", "IN", "India", "Bengaluru", 77.5946, 12.9716),
    market(
        "singapore",
        "SG",
        "Singapore",
        "Singapore",
        103.8198,
        1.3521,
    ),
    market(
        "australia",
        "AU",
        "Australia",
        "Brisbane",
        153.0251,
        -27.4698,
    ),
    market("brazil", "BR", "Brazil", "São Paulo", -46.6333, -23.5505),
];

pub(crate) const MARKET_COUNT: usize = MARKETS.len();

pub(crate) fn has_market(slug: &str) -> bool {
    MARKETS.iter().any(|m| m.slug == slug)
}

#[component]
fn GlobalMap() -> impl IntoView {
    view! {
        <div class="world-frame global-board">
            <div class="globe-heading"><span><Icon name="globe"/>"Global market index"</span><a href="#/markets">"Compare plans"</a></div>
            <div class="world-picture">
                <img src="assets/world-markets.webp" fetchpriority="high" alt="World map with the Miami pilot in southeast Florida and candidate cities across five continents."/>
                <nav class="world-pins" aria-label="Pilot and candidate cities">
                    {MARKETS.iter().enumerate().map(|(i,m)|{
                        let (x, y) = m.position;
                        let label = if i == 0 {"Miami, Florida · US pilot".to_owned()} else {format!("{} · {}",m.city,m.country)};
                        let href = if i == 0 {"#/miami-pilot".to_owned()} else {format!("#/markets/{}", m.slug)};
                        view!{<a class="country-pin" class:first-wave=i<2 class:annotated=matches!(m.slug,"us"|"uae") href=href
                            style=format!("left:{x}%;top:{y}%") data-market=m.slug aria-label=label.clone() title=label>
                            <i></i><span>{m.city}</span></a>}
                    }).collect_view()}
                </nav>
            </div>
            <div class="world-index">
                <div class="market-key"><span><i class="initial"></i>"Initial plan"</span><span><i></i>"Expansion candidate"</span></div>
                <nav class="country-index" aria-label="Country plans">
                    {MARKETS.iter().enumerate().map(|(i,m)|view!{<a href=format!("#/markets/{}",m.slug) class:first-wave=i<2>
                        <small>{m.code}</small><span>{m.country}</span></a>}).collect_view()}
                </nav>
            </div>
        </div>
    }
}

#[component]
pub fn Overview() -> impl IntoView {
    let cap = usd(assumptions().investment_cap);
    let price = usd(assumptions().website_package_price);
    view! {
        <section class="entrance" aria-labelledby="entrance-title">
            <div class="entrance-grid" aria-hidden="true"></div>
            <div class="wrap entrance-inner">
                <div class="entry-panels">
                    <div class="entrance-copy">
                        <div class="technical-kicker"><i></i>"Global markets / Investor presentation"</div>
                        <h1 id="entrance-title"><span class="name-line">"Relevant Search Directory"</span><em>"Investment"</em><span>"Atlas"</span></h1>
                        <p>{format!("A proposed directory for finding local businesses that are open. Starting in Miami, the founder in India plans to fund a US-based team to recruit businesses with free listings for the first {} months. Businesses can also buy sponsored placement or a website and active marketing.",assumptions().free_listing_months)}</p>
                        <div class="entrance-buttons"><a class="enter-atlas" href="#/atlas"><Icon name="map"/>"Enter the atlas"</a><a class="enter-guide" href="#/guide/product-model"><Icon name="play"/>"Follow the investment case"</a></div>
                        <div class="entrance-links"><a href="#/product-model">{format!("{price}/month website + active marketing")}</a><a href="#/refer"><Icon name="share"/>"Refer an investor"</a></div>
                    </div>
                    <GlobalMap/>
                </div>
                <div class="entrance-metrics">
                    <a href="#/markets"><strong>{MARKETS.len()}</strong><span>"Target "<br/>"markets"</span></a>
                    <a href="#/miami-pilot"><strong>"90"<small>"d"</small></strong><span>"Proposed "<br/>"Miami pilot"</span></a>
                    <a href="#/capital-plan"><strong>"12"</strong><span>"Months of "<br/>"execution"</span></a>
                    <a class="entrance-gap" href="#/funding-request"><strong>{cap}</strong><span>"Total "<br/>"investment cap"</span></a>
                </div>
            </div>
        </section>
    }
}

#[component]
pub fn FundingRequest() -> impl IntoView {
    let summary = Memo::new(|_| current_summary());
    let cap = usd(assumptions().investment_cap);
    view! {<article class="request-panel"><div class="section-kicker">"Funding request"</div><h1>"Capital for the next 12 months"</h1>
        <p class="request-lead">{format!("The founder has capped total investment at {cap}. The base plan funds a US-based team to offer free business listings for the first {} months, starting with Miami plumbers.",assumptions().free_listing_months)}</p>
        <div class="funding-banner"><span>"Investment requested for this scenario · USD"</span><strong>{move||usd(summary.get().investment_request())}</strong>
        <p>{move||summary.with(|s| if s.unfunded_amount() > 0.0 {
            format!("This scenario needs {} to maintain its {} reserve. The cap leaves {} unfunded.",usd(s.funding_gap),usd(s.reserve),usd(s.unfunded_amount()))
        } else {
            format!("This scenario’s investment covers the modeled cash need, including a {} minimum reserve.",usd(s.reserve))
        })}</p><a class="button gold" href="#/capital-plan">"Edit the capital plan"</a></div>
        <div class="request-facts"><div><h2>"What the money buys"</h2><p>{move||format!("{} in modeled operating spend covers a US-based search and advertising team, campaign assets, merchant onboarding and local market validation.",usd(summary.get().total_spend))}</p></div>
        <div><h2>"Day 90 in Miami"</h2><p>{move||format!("The first 90 days allocate {} to recruit businesses, verify their listings and count qualified inquiries. Track paid orders and renewals separately for merchants who opt in.",usd(summary.get().pilot_spend))}</p></div>
        <div><h2>"Milestone at month 12"</h2><p>{move||summary.get().milestone}</p></div></div>
        <div class="request-end"><div><h2>"Investment terms"</h2><p>"The founder still needs to confirm the investment instrument, terms and investor contact."</p></div><div class="referral-actions"><a class="button plain" href="#/evidence">"Review evidence"</a><a class="button gold" href="#/refer">"Refer an investor"</a></div></div>
    </article>}
}
