use crate::finance::{assumptions, base_summary, current_summary, usd};
use leptos::prelude::*;

const MIAMI_QCEW: &str = "https://data.bls.gov/cew/data/api/2026/2/area/12086.csv";
const QCEW_TRADES: &str =
    "https://www.bls.gov/cew/classifications/industry/qcew-naics-hierarchy-crosswalk.htm";

const BLS_WEB: &str =
    "https://www.bls.gov/ooh/computer-and-information-technology/web-developers.htm";
const BLS_MARKETING: &str =
    "https://www.bls.gov/ooh/business-and-financial/market-research-analysts.htm";
const BLS_EDITOR: &str = "https://www.bls.gov/ooh/media-and-communication/editors.htm";
const BLS_SERVICE: &str = "https://www.bls.gov/ooh/office-and-administrative-support/customer-service-representatives.htm";

#[component]
fn Intro(label: &'static str, title: &'static str, text: &'static str) -> impl IntoView {
    view! {
        <header class="dv-intro"><span class="dv-eyebrow">{label}</span><h1>{title}</h1><p>{text}</p></header>
    }
}

#[component]
fn SourceLink(href: &'static str, children: Children) -> impl IntoView {
    view! { <a class="dv-link" href=href target="_blank" rel="noopener noreferrer">{children()}</a> }
}

#[component]
pub fn ProductModel() -> impl IntoView {
    let cfg = assumptions();
    let prices = cfg.rank_prices;
    let immediate = RwSignal::new(true);
    let preview = RwSignal::new(false);
    view! {
        <article class="district-view dv-product">
            <Intro label="Product model · proposed" title="Who can fix a leaking sink in Miami today?" text="A homeowner needs a plumber who serves their neighborhood and can answer now. Relevant Search Directory would let them check those details before calling. The merchant’s reply tells the team whether the match worked."/>
            <section class="dv-group"><h2>"Try the proposed listing"</h2><p class="dv-sub">"Interactive example · Miami plumbing"</p>
                <div class="dv-interactive">
                    <div class="dv-switches" role="group" aria-label="Choose a service window">
                        <button type="button" class:chosen=move||immediate.get() aria-pressed=move||immediate.get().to_string() on:click=move |_|{immediate.set(true);preview.set(false); }>"Help today"</button>
                        <button type="button" class:chosen=move||!immediate.get() aria-pressed=move||(!immediate.get()).to_string() on:click=move |_|{immediate.set(false);preview.set(false); }>"Scheduled work"</button>
                    </div>
                    <div class="dv-listing-layout">
                    <div class="dv-listing-sample"><div class="dv-sample-query"><span aria-hidden="true"></span>{move||if immediate.get() {"plumber open now in Miami"}else{"fixture replacement in Miami"}}</div>
                        <div class="dv-listing-body"><span class="dv-micro">"Sample listing · Miami, Florida"</span><h3>{move||if immediate.get() {"Same-day plumbing repair"}else{"Scheduled plumbing visit"}}</h3>
                        <dl class="dv-record-fields">
                            <div><dt>"Service area"</dt><dd>"Miami · Brickell"</dd></div>
                            <div><dt>"Service requested"</dt><dd>{move||if immediate.get() {"Repair a leaking sink"}else{"Replace a kitchen faucet"}}</dd></div>
                            <div><dt>"Availability"</dt><dd>{move||if immediate.get() {"Ask dispatch about today"}else{"Confirm an appointment window"}}</dd></div>
                        </dl><button type="button" class="dv-primary" on:click=move |_|preview.set(true)>{move||if immediate.get() {"Simulate a call"}else{"Simulate a quote request"}}</button></div></div>
                        <aside class="dv-contact-inspector" aria-live="polite"><span class="dv-micro">"Operator view"</span>
                            <h3>{move||if preview.get() {"Sample inquiry record"}else{"Before the first contact"}}</h3>
                            {move||if preview.get() {view!{
                              <dl class="dv-record-fields"><div><dt>"Source"</dt><dd>{if immediate.get() {"Paid search · call"}else{"Organic search · quote request"}}</dd></div>
                              <div><dt>"Service fit"</dt><dd>"Awaiting merchant reply"</dd></div><div><dt>"Outcome"</dt><dd>"Booking unconfirmed"</dd></div></dl>
                              <p>"A distinct, local request for work the merchant serves can qualify. A booking requires a separate merchant confirmation."</p>
                            }.into_any()}else{view!{
                              <p>"The team would ask the merchant to confirm hours, service radius, permission to publish and who answers customer requests."</p>
                              <p class="dv-inspector-hint">"Try the contact button to see the fields the pilot would capture."</p>
                            }.into_any()}}
                        </aside>
                    </div>
                </div>
            </section>
            <section class="dv-group"><h2>"How a merchant participates"</h2><div class="dv-grid-three">
                <div class="dv-card"><span class="dv-label">"Founder-confirmed launch offer"</span><h3>"Basic business listing"</h3><strong class="dv-number">"Free"<small>{format!(" / months 1–{}",cfg.free_listing_months)}</small></strong><p>"A business can opt in with its service area, hours and contact route. Both paid offers are optional. The founder has yet to set basic listing terms after the free launch period."</p></div>
                <div class="dv-card"><span class="dv-label dv-proposed">"Proposed"</span><h3>"Sponsored positions"</h3><strong class="dv-number">{usd(prices.iter().sum())}<small>"/ sold-out month"</small></strong><p>{format!("In one marketed city and category, fixed monthly positions would cost {}, {} and {} for first, second and third. A merchant can opt in from month one when the category is actively marketed. Each position sells once per calendar month.",usd(prices[0]),usd(prices[1]),usd(prices[2]))}</p><a class="dv-link" href="#/economics">"Test the economics"</a></div>
                <div class="dv-card"><span class="dv-label">"Founder-supplied price"</span><h3>"Website and active marketing"</h3><strong class="dv-number">{usd(cfg.website_package_price)}<small>"/ month"</small></strong><p>"Available from month one to merchants with a free listing or any sponsored rank. Count its fee and delivery cost separately. The founder must confirm the website scope, marketing deliverables and contract."</p></div>
            </div></section>
        </article>
    }
}

struct JourneyStep {
    name: &'static str,
    title: &'static str,
    text: &'static str,
    record: &'static str,
}

const JOURNEY: [JourneyStep; 5] = [
    JourneyStep {
        name: "Search",
        title: "A homeowner needs an open plumber",
        text: "A leaking sink prompts a search for “plumber open now in Miami.” A paid ad or an organic search result leads to a local plumbing page.",
        record: "Record the campaign and click ID for an ad, or the organic landing page and referrer.",
    },
    JourneyStep {
        name: "Compare",
        title: "Check who can take the job",
        text: "The proposed Miami page shows service areas, checked opening hours and clearly marked sponsored positions. The homeowner compares businesses that can serve their neighborhood.",
        record: "Log the city, category, business ID, placement rank and listing visit.",
    },
    JourneyStep {
        name: "Contact",
        title: "Call or request a quote",
        text: "The homeowner calls a tracked number or submits a quote request to the selected plumber. The operator checks that it is a distinct local service request.",
        record: "Match the call or form ID to its source. Remove spam, repeat contacts and requests outside the service area.",
    },
    JourneyStep {
        name: "Attribute",
        title: "Connect the inquiry to the campaign",
        text: "The acquisition specialist links the customer contact to the original source and advertiser. The plumber confirms service fit and whether the inquiry became a booked job.",
        record: "Reconcile ad spend, click, qualified inquiry, merchant disposition and booked work in a weekly report.",
    },
    JourneyStep {
        name: "Follow up",
        title: "The plumber reports what happened",
        text: "Ask whether the plumber answered, accepted the inquiry and booked work. Reconfirm listing details and interest in receiving more customers. For an expiring paid purchase, record the merchant’s renewal decision.",
        record: "Record contacted merchants, responses, accepted inquiries and jobs booked. Calculate paid renewal only among customers whose paid term has ended.",
    },
];

#[component]
fn CustomerJourney() -> impl IntoView {
    let step = RwSignal::new(0usize);
    view! {
        <section class="dv-group"><h2>"Follow a Miami homeowner"</h2><p class="dv-sub">"Illustrative customer journey · proposed tracking"</p>
        <div class="dv-interactive"><div class="dv-switches" role="group" aria-label="Customer journey stages">
        {JOURNEY.iter().enumerate().map(|(i,s)|view!{<button type="button" class:chosen=move||step.get()==i aria-pressed=move||(step.get()==i).to_string() on:click=move |_|step.set(i)>{s.name}</button>}).collect_view()}
        </div><div class="dv-step" aria-live="polite">{move||{let s=&JOURNEY[step.get()];view!{
            <div><h3>{s.title}</h3><p>{s.text}</p></div><aside><b>"Evidence to capture"</b><p>{s.record}</p></aside>
        }}}</div></div></section>
    }
}

const PHASES: [(&str, &str, &str, &str, &str); 3] = [
    (
        "Days 1–30",
        "Build the baseline",
        "Founder, technical SEO lead and listings specialist",
        "Invite plumbers to a free basic listing. Record permission to publish, verified hours and service area, last check date and a working phone or quote route. Test a contact end to end.",
        "Release the paid-search test only when verified listings can answer demand and tracking reconciles.",
    ),
    (
        "Days 31–60",
        "Buy a bounded sample",
        "Paid acquisition specialist and merchant outreach lead",
        "Run capped paid search alongside organic search. Record unique qualified inquiries by source, cost per paid-search inquiry and whether the merchant responded or accepted the job. Log optional purchases separately.",
        "Pause weak queries or geographic segments. Release the next cap only if inquiries are traceable and merchants can fulfill them.",
    ),
    (
        "Days 61–90",
        "Review listing traction",
        "Founder and acquisition specialist",
        "Report merchant opt-ins, the share of listings rechecked and current, distinct qualified inquiries, merchant response and booked work. Report paid opt-ins, collections and any eligible renewals as a separate cohort.",
        "Release one further test when verified supply can serve demand and merchants respond within the agreed inquiry-cost limit. Otherwise fix stale details, pause costly terms or extend the sample.",
    ),
];

#[component]
fn PilotDecision() -> impl IntoView {
    let selection = RwSignal::new(0usize);
    let choices = [
        (
            "Test a second category",
            "Release a limited follow-up test",
            "A dated roster shows current listings. Distinct local inquiries reach those businesses, merchants respond, and paid-search inquiry cost stays inside the limit set before launch.",
            "Authorize a single city-category with its own budget. Keep the Miami cohort separate so the team can compare results.",
        ),
        (
            "Extend the pilot",
            "Resolve gaps in the evidence",
            "Merchants opt in, but too few inquiries have a confirmed outcome. The team cannot yet tell whether the problem is demand, contact routing or missing responses.",
            "Recheck phone and quote routes, follow up with merchants and repeat the same bounded test before opening another market.",
        ),
        (
            "Pause paid search",
            "Protect the remaining budget",
            "Clicks repeatedly exceed the agreed inquiry-cost limit, or verified merchants cannot serve the requests that arrive.",
            "Stop the affected keywords. Keep organic tracking and merchant verification running while the team corrects coverage and service intent.",
        ),
    ];
    view! {
        <section class="dv-group dv-pilot-decision"><span class="dv-micro">"Investor review · day 90"</span><h2>"What would justify the next dollar?"</h2>
            <p>"The founder’s proposed review includes a dated listing roster, source-tagged inquiry records, merchant replies and actual spend against the pilot cap. Select a possible decision to inspect the evidence behind it."</p>
            <div class="dv-interactive"><div class="dv-switches" role="group" aria-label="Possible day-90 decisions">
            {choices.iter().enumerate().map(|(i,(name,..))|view!{<button type="button" class:chosen=move||selection.get()==i aria-pressed=move||(selection.get()==i).to_string() on:click=move |_|selection.set(i)>{*name}</button>}).collect_view()}</div>
            <div class="dv-step" aria-live="polite">{move||{let (_,title,evidence,decision)=choices[selection.get()];view!{
                <div><span class="dv-micro">"Evidence pattern"</span><h3>{title}</h3><p>{evidence}</p></div><aside><b>"Spending decision"</b><p>{decision}</p></aside>
            }}}</div></div>
        </section>
    }
}

#[component]
pub fn MiamiPilot() -> impl IntoView {
    let summary = base_summary();
    let media = allocation("us-media", 1);
    let last_pilot_month = (media.start + media.months.saturating_sub(1)).min(3);
    let active = media.months > 0 && media.start <= last_pilot_month && media.monthly_usd > 0.0;
    let media_window = if !active {
        "Monthly media cap · M1–3".to_owned()
    } else if media.start == last_pilot_month {
        format!("Monthly media cap · M{}", media.start)
    } else {
        format!("Monthly media cap · M{}–{}", media.start, last_pilot_month)
    };
    view! {
        <article class="district-view dv-pilot">
            <div class="dv-pilot-head"><Intro label="Miami pilot · proposed" title="From a leaking sink to an answered call" text="Start with one trade in one city. Can a roster of verified Miami plumbers produce real inquiries at a cost the business can sustain? The proposed pilot gives investors a spending decision in 90 days."/><figure><img src="./assets/miami-service.webp" alt="" width="480" height="320"/></figure></div>
            <div class="dv-stat-strip"><div><span>"Test period"</span><strong>"90 days"</strong></div><div><span>"Base pilot spend cap"</span><strong>{usd(summary.pilot_spend)}</strong></div><div><span>{media_window}</span><strong>{usd(if active {media.monthly_usd} else {0.0})}</strong></div></div>
            <CustomerJourney/>
            <PilotDecision/>
            <div class="dv-note"><b>"An optional merchant purchase. "</b>{format!("A Miami plumber buying second position at {} can also choose the founder’s {} monthly website and active marketing package. Together they cost {} for that month. A basic listing is free during the first six months. Neither purchase is required.",usd(assumptions().rank_prices[1]),usd(assumptions().website_package_price),usd(assumptions().rank_prices[1]+assumptions().website_package_price))}</div>
            <section class="dv-group"><h2>"Two acquisition programs"</h2><div class="dv-grid-two">
                <div class="dv-card"><span class="dv-label">"Consumer demand"</span><h3>"Acquire a qualified inquiry"</h3><p>"Local search ads reach households looking for help. Compare paid and organic cohorts on landing-page visits, contact rate and validated local requests."</p><div class="dv-equation">"Consumer cost per qualified inquiry = paid media spend ÷ unique paid qualified inquiries"</div></div>
                <div class="dv-card"><span class="dv-label">"Merchant supply"</span><h3>"Recruit participating plumbers"</h3><p>"Track merchants contacted, opt-ins, verified active listings and responses to inquiries. Ask separately for consent to paid inventory emails. Record paid purchases and eligible renewals independently."</p><div class="dv-equation">"Cost per verified opt-in = outreach spend ÷ new opted-in, verified merchants"</div></div>
            </div></section>
            <section class="dv-group"><h2>"Three spending decisions"</h2><p class="dv-sub">"Proposed phases · illustrative base caps include the full allocated team and media spend"</p><div class="dv-phases">{PHASES.iter().enumerate().map(|(i,(days,title,owner,evidence,decision))|view!{
                <div class="dv-phase"><div><span class="dv-label dv-proposed">{*days}</span><h3>{*title}</h3><b class="dv-cap">{usd(summary.monthly_spend[i])}" cap"</b></div><div><dl class="dv-dl"><dt>"Owner"</dt><dd>{*owner}</dd><dt>"Evidence"</dt><dd>{*evidence}</dd><dt>"Decision"</dt><dd>{*decision}</dd></dl></div></div>
            }).collect_view()}</div></section>
            <section class="dv-group dv-alert"><h2>"If clicks cost more than the slot earns"</h2><p>"Use the High CPC preset to see how fewer inquiries change advertiser value. When qualified jobs cannot cover the placement fee or direct costs exceed collections, the founder pauses the affected paid keywords. Keep listing verification and organic attribution running, test tighter service areas and search intent, then review a fresh cohort before restarting spend."</p><a class="dv-link" href="#/economics">"Open the economics calculator"</a></section>
            <details class="dv-details"><summary>"Preview the proposed auction email"</summary>
                <div class="dv-email"><span class="dv-label dv-proposed">"Illustrative merchant email"</span><dl class="dv-dl"><dt>"Sent"</dt><dd>"Wednesday, December 2, 2026"</dd><dt>"Audience"</dt><dd>"Eligible Miami plumbers who opted in"</dd><dt>"Subject"</dt><dd>"Saturday bidding for January’s Miami plumbing placements"</dd></dl>
                <p>"Bidding opens Saturday, December 5, at 10:00 a.m. and closes at 4:00 p.m. Miami time (EST). This round covers available Miami plumbing positions for January 1–31, 2027. Only positions still open when bidding begins are offered."</p>
                <p>"To stop receiving weekly inventory emails, use the unsubscribe link in any invitation or reply “unsubscribe.”"</p></div>
                <p class="dv-note">"Pilot launch uses fixed prices. If competition supports bidding, weekly invitations rotate unsold ranks, city categories or future months. Lock each city, category, rank and month as soon as it sells. Auction premiums start at zero in the model."</p>
            </details>
        </article>
    }
}

struct Market {
    slug: &'static str,
    name: &'static str,
    stage: &'static str,
    candidates: &'static str,
    thesis: &'static str,
    demand: &'static str,
    supply: &'static str,
    localization: &'static str,
    gate: &'static str,
    stop: &'static str,
    media: &'static str,
    local: Option<&'static str>,
}
const MARKETS: [Market; 11] = [
    Market {
        slug: "us",
        name: "United States",
        stage: "Pilot and domestic replication",
        candidates: "Miami plumbers · Tampa HVAC contractors",
        thesis: "Prove that Miami merchants join, maintain accurate listings and answer qualified inquiries, then test one different city–category pair. Tampa HVAC is an illustrative replication candidate. Select the actual market after comparing merchant density, search intent and contact costs.",
        demand: "Run a geographically bounded paid-search cohort alongside organic city-category traffic. Review calls and quote requests for real service intent. Keep the Tampa cohort separate from Miami.",
        supply: "Verify a local contractor roster, invite merchants to the free launch listing during Eastern business hours and track opt-ins and responses. Separately offer fixed-price positions in actively marketed categories.",
        localization: "Verify service ZIP codes, local hours and holiday changes. Publish useful neighborhood coverage and clear call or quote actions only once enough businesses can fulfill demand.",
        gate: "Authorize a second US city after Miami shows verified listing coverage, qualified inquiries within the agreed cost limit and engaged merchants. Require paid contribution and eligible renewal evidence before expanding paid inventory.",
        stop: "Pause the paid terms that fail the inquiry-cost test. Keep organic contacts and merchant interviews running to distinguish weak demand from an inaccurate page.",
        media: "us-media",
        local: None,
    },
    Market {
        slug: "canada",
        name: "Canada",
        stage: "Conditional market validation",
        candidates: "Toronto plumbers · Ottawa HVAC contractors",
        thesis: "Shortlist Toronto plumbing and Ottawa HVAC as illustrative candidates. Choose one city and one category after verifying merchant availability, local search behavior and willingness to pay.",
        demand: "Interview households about how they look for an open contractor. Test English search terms for the selected service area, then compare paid and organic qualified contacts in a Canadian cohort.",
        supply: "Recruit merchants locally and confirm permission for email invitations. Ask them to price their work in Canadian dollars and record their response to a clearly stated currency and monthly offer.",
        localization: "A local reviewer checks postal codes, province conventions, phone routing and seasonal service terms. Validate French-language coverage where it is relevant to the chosen area.",
        gate: "Release the local test budget after Miami demonstrates verified supply, qualified inquiries and merchant responses. Expand paid inventory once local collections, contribution and eligible advertiser renewals support it.",
        stop: "Hold added cities and media if merchants cannot serve the cohort, acquisition costs exceed the agreed ceiling or local-language coverage is thin.",
        media: "ca-media",
        local: Some("ca-local"),
    },
    Market {
        slug: "uk",
        name: "United Kingdom",
        stage: "Optional UK discovery test",
        candidates: "Manchester emergency plumbers · Birmingham independent garages",
        thesis: "Choose one service and one city. Test whether a search for an open plumber in Manchester, or a garage in Birmingham, can lead to work the merchant will pay to acquire.",
        demand: "Compare paid and organic contacts for an emergency repair against scheduled servicing. Ask the caller which postcode and time window they need before counting an inquiry.",
        supply: "Interview independent operators about dispatch hours, call-out limits and a GBP monthly offer. Recruit one paying cohort and assign a local callback owner.",
        localization: "Check UK service terms, postcodes, bank-holiday hours and local call routing. Have merchants confirm the difference between workshop opening and actual dispatch.",
        gate: "Approve a bounded campaign once test calls reach available operators. Repeat the category only after collected fees cover direct costs and expiring advertisers renew.",
        stop: "Pause emergency keywords when callers repeatedly reach voicemail. Verify the dispatch rota or test booked daytime jobs before buying another cohort.",
        media: "uk-media",
        local: Some("uk-local"),
    },
    Market {
        slug: "germany",
        name: "Germany",
        stage: "Optional German-language discovery test",
        candidates: "Hamburg heating contractors · Leipzig auto workshops",
        thesis: "Test a German-language service page with either Hamburg heating contractors or Leipzig Kfz-Werkstätten. The category must capture a caller’s actual repair need.",
        demand: "Compare Heizungsnotdienst searches with planned heating maintenance, or same-day vehicle repair with workshop appointments. Qualify local service fit and booked work separately.",
        supply: "Use a German-speaking caller to verify the service radius and hours. Ask each operator what information they need before dispatch and whether a EUR monthly campaign is viable.",
        localization: "Validate German service names, city districts, postal areas and opening-hour conventions. Test the call and quote flow with a local reviewer.",
        gate: "Fund more inventory after attributable German-language inquiries, merchant collections, positive direct contribution and paid renewal in the chosen city.",
        stop: "Pause a service term if reports show maintenance requests reaching emergency operators. Correct routing and retest locally before adding a city.",
        media: "de-media",
        local: Some("de-local"),
    },
    Market {
        slug: "india",
        name: "India",
        stage: "Optional domestic demand test",
        candidates: "Bengaluru AC repair · Pune appliance repair",
        thesis: "The founder is based in India. To validate an Indian customer market, interview operators in Bengaluru or Pune, establish an independent cohort, and test willingness to pay for attributable service requests.",
        demand: "Compare a call and a messaging inquiry for a single repair category. Verify the neighborhood, appliance problem, availability and eventual booking.",
        supply: "Recruit repair operators by service area, validate their hours and ask how they value an incremental job. Record willingness to pay and actual collections in INR.",
        localization: "Pilot English and locally preferred wording confirmed in interviews. Check PIN codes, neighborhood aliases, mobile reachability and technician availability.",
        gate: "Count paid renewals, direct contribution and qualified local jobs separately from the founder’s existing network before approving another city.",
        stop: "If contacts arrive outside the technician’s service area, pause the campaign, tighten its geography and verify the merchant’s dispatch radius.",
        media: "in-media",
        local: Some("in-local"),
    },
    Market {
        slug: "australia",
        name: "Australia",
        stage: "Optional Australian discovery test",
        candidates: "Brisbane emergency electricians · Adelaide after-hours plumbers",
        thesis: "Test one trade in Brisbane or Adelaide. Confirm that advertised after-hours service reaches an operator who can actually send help.",
        demand: "Compare suburb-specific urgent searches with routine service queries. Track calls that reach a dispatcher, qualify for service and convert to booked work.",
        supply: "Interview local trades during their own business hours. Verify the advertised service, coverage and availability, then test an AUD monthly placement offer.",
        localization: "Check suburb names, postcodes, state abbreviations, local time and after-hours instructions. Have a local reviewer make a test call at the advertised time.",
        gate: "Proceed after accurate dispatch coverage, paid inventory and realized contribution support renewal at the city level.",
        stop: "Pause suburb groups with poor fulfillment. Recheck service areas and shift coverage before committing further media.",
        media: "au-media",
        local: Some("au-local"),
    },
    Market {
        slug: "brazil",
        name: "Brazil",
        stage: "Optional Portuguese-language discovery test",
        candidates: "São Paulo plumbers · Curitiba auto mechanics",
        thesis: "Test Portuguese searches for encanadores in São Paulo or oficinas mecânicas in Curitiba. Compare the channel customers prefer with what merchants can answer.",
        demand: "Attribute calls and consented messaging requests separately. Record bairro, requested service and booked work so repeat messages count as one qualified inquiry.",
        supply: "Use Portuguese-speaking outreach to verify active merchants and their contact channel. Confirm service neighborhood, hours, BRL billing preferences and purchase decisions.",
        localization: "Validate Brazilian Portuguese wording, bairros, CEPs and local phone formats. Test call and messaging links with a local reviewer.",
        gate: "Release further budget once the team can reconcile contacts, merchant payments, direct costs and actual paid renewals in the test category.",
        stop: "Pause paid clicks if messages go unanswered or duplicate conversations inflate inquiry counts. Fix response coverage before testing another cohort.",
        media: "br-media",
        local: Some("br-local"),
    },
    Market {
        slug: "uae",
        name: "United Arab Emirates",
        stage: "Optional UAE discovery test",
        candidates: "Dubai AC repair · Abu Dhabi plumbers",
        thesis: "Compare air-conditioning repair in Dubai with plumbing in Abu Dhabi. Select one city, service and catchment after interviewing local operators about dispatch access and the jobs they accept.",
        demand: "Test Arabic and English service queries in a bounded area. Record building or neighborhood, urgency and whether the operator can enter the property and attend the job.",
        supply: "Verify providers directly in Dubai or Abu Dhabi, including service radius, actual staffed hours and preferred contact language. Test an AED placement offer and collect a renewal decision.",
        localization: "Review Arabic and English names, emirate and neighborhood boundaries, map pins and mobile contact paths. Check each service area with a local reviewer.",
        gate: "Release the one-city test only after dispatch details, bilingual tracking and a staffed partner are verified. Upgrade the cohort after collected fees cover costs and eligible merchants renew.",
        stop: "Pause ads reaching customers outside verified neighborhoods. Recheck access requirements and dispatcher coverage before allocating another month.",
        media: "ae-media",
        local: Some("ae-local"),
    },
    Market {
        slug: "singapore",
        name: "Singapore",
        stage: "Optional Singapore discovery test",
        candidates: "Tampines air-conditioner servicing · Jurong East appliance repair",
        thesis: "Compare two planning areas within Singapore. Test one service catchment before modeling nationwide inventory, and avoid selling overlapping city-level positions.",
        demand: "Compare same-day air-conditioner requests with planned servicing. Validate postal sector, building access, requested work and an accepted appointment.",
        supply: "Verify whether each operator serves the selected area and whether a published contact channel reaches the person handling bookings. Test local SGD pricing with eligible merchants.",
        localization: "Confirm locally used service terms, planning-area boundaries, postal sectors and language preferences. Test the full contact route using a local number.",
        gate: "Proceed only when one clearly defined inventory area has verified providers, tracked accepted inquiries, positive direct contribution and real paid renewals.",
        stop: "Pause geographic expansion when the same dispatch team would be counted twice. Deduplicate operators and narrow the service area before retesting.",
        media: "sg-media",
        local: Some("sg-local"),
    },
    Market {
        slug: "egypt",
        name: "Egypt",
        stage: "Optional Egyptian discovery test",
        candidates: "Cairo AC repair · Alexandria appliance repair",
        thesis: "Choose an Arabic-language repair category in Cairo or Alexandria after confirming a local reviewer and merchants willing to track job outcomes.",
        demand: "Compare urgent repair searches with scheduled maintenance. Qualify the customer’s district, equipment, channel and appointment outcome before counting an inquiry.",
        supply: "Recruit technicians in local business hours, verify service coverage by district and test willingness to pay in EGP. Reconcile a real collection before extending paid media.",
        localization: "Check Arabic service wording and neighborhood aliases, phone and messaging routes, stated availability and local payment preferences.",
        gate: "Advance after the local partner reconciles unique qualified inquiries, booked work, collected placement fees and renewals for the chosen category.",
        stop: "Pause ads if inquiries go to unavailable providers or collection fails. Correct local coverage and billing before buying another cohort.",
        media: "eg-media",
        local: Some("eg-local"),
    },
    Market {
        slug: "saudi-arabia",
        name: "Saudi Arabia",
        stage: "Optional Saudi discovery test",
        candidates: "Riyadh electricians · Jeddah AC repair",
        thesis: "Start with Riyadh electrical services or Jeddah AC repair. Verify a city-specific roster and dispatch availability before publishing any sponsored positions.",
        demand: "Test local Arabic service terms, add English only where interviews support it, and track whether each inquiry becomes an accepted local job.",
        supply: "Have a local partner validate the merchant’s service, district coverage, contact language and availability. Test a clearly denominated SAR monthly offer.",
        localization: "Check district names, map locations, local operating schedules and preferred calling or messaging channel. Make a test request during the advertised window.",
        gate: "Release the category after a successful tracking test. Expand after local payments, direct contribution and paid renewals justify further spend.",
        stop: "Hold extra city inventory while calls or messages go unanswered. Recheck coverage and response times with merchants before relaunch.",
        media: "sa-media",
        local: Some("sa-local"),
    },
];

struct GrowthSignal {
    slug: &'static str,
    name: &'static str,
    metric: &'static str,
    period: &'static str,
    finding: &'static str,
    scope: &'static str,
    publisher: &'static str,
    url: &'static str,
}
const GROWTH_SIGNALS: [GrowthSignal; 4] = [
    GrowthSignal {
        slug: "uae",
        name: "United Arab Emirates · Dubai",
        metric: "+13.2%",
        period: "End 2024 to end 2025",
        finding: "Dubai Chamber of Commerce reported 292,486 active members at year-end 2025, up from 258,318 a year earlier.",
        scope: "This is membership of the Dubai chamber across industries. Abu Dhabi and the shortlisted service categories need separate merchant counts.",
        publisher: "Dubai Chambers · 2025 annual report",
        url: "https://www.dubaichambers.com/documents/20119/0/DC%2BAR%2B2025%2B-%2BEnglish%2B1.pdf/bf2038f4-6774-354f-5305-b26261068d82#page=17",
    },
    GrowthSignal {
        slug: "singapore",
        name: "Singapore",
        metric: "+1,756 entities",
        period: "September to October 2026",
        finding: "ACRA reported 640,842 live business entities in October, compared with 639,086 in September. October had 6,994 formations and 5,238 cessations.",
        scope: "The registry spans entity types and industries nationwide. Confirm distinct service providers in each proposed catchment.",
        publisher: "ACRA · monthly business registry statistics",
        url: "https://www.acra.gov.sg/resources/business-registry-statistics/",
    },
    GrowthSignal {
        slug: "egypt",
        name: "Egypt",
        metric: "About 20% growth",
        period: "H1 2026 versus H1 2025",
        finding: "Egypt’s Ministry of Investment and Foreign Trade reported approximately 26,500 new company formations in the first half of 2026, about 20% more than in the same period of 2025.",
        scope: "The measure covers nationwide formations. Interview active operators in Cairo and Alexandria to establish the addressable service roster.",
        publisher: "Egyptian investment ministry · H1 2026 bulletin (Arabic)",
        url: "https://www.mift.gov.eg/Blog/Details/366",
    },
    GrowthSignal {
        slug: "saudi-arabia",
        name: "Saudi Arabia",
        metric: "+18% over five years",
        period: "Five years through Q2 2026",
        finding: "The Ministry of Commerce reported 1.28 million individual establishments, an 18% increase over five years. More than 1.91 million active commercial registrations of all types were recorded at Q2 2026.",
        scope: "These are national registration measures. Check active trade, service area and willingness to pay in Riyadh or Jeddah before sizing a campaign.",
        publisher: "Saudi Ministry of Commerce · Q2 2026 bulletin (Arabic)",
        url: "https://mc.gov.sa/ar/mediacenter/News/Pages/09-07-26-01.aspx",
    },
];

struct MarketAllocation {
    monthly_usd: f64,
    start: usize,
    months: usize,
}

impl MarketAllocation {
    fn window(&self) -> String {
        if self.months == 0 || self.monthly_usd == 0.0 {
            return "inactive".to_owned();
        }
        if self.months == 1 {
            return format!("M{}", self.start);
        }
        format!("M{}–{}", self.start, self.start + self.months - 1)
    }

    fn total(&self) -> f64 {
        self.monthly_usd * self.months as f64
    }

    fn display(&self) -> String {
        format!(
            "{} per month × {} months · {} total",
            usd(self.monthly_usd),
            self.months,
            usd(self.total())
        )
    }
}

fn allocation(id: &str, scenario: usize) -> MarketAllocation {
    let cfg = assumptions();
    let line = cfg
        .lines
        .iter()
        .find(|l| l.id == id)
        .expect("validated market allocation");
    let exchange = if line.currency == "INR" {
        cfg.inr_per_usd
    } else {
        1.0
    };
    let start = line.start[scenario];
    let months = line.duration[scenario].min(13usize.saturating_sub(start));
    MarketAllocation {
        monthly_usd: line.cost * line.quantity[scenario] / exchange,
        start,
        months,
    }
}

fn base_line_total(id: &str) -> String {
    usd(allocation(id, 1).total())
}

fn optional_envelope(prefix: &str) -> String {
    let total = ["media", "local", "merchant"]
        .iter()
        .map(|kind| allocation(&format!("{prefix}-{kind}"), 2).total())
        .sum();
    usd(total)
}

#[component]
pub fn Markets(#[prop(into)] market: Signal<String>) -> impl IntoView {
    let selected = move || {
        MARKETS
            .iter()
            .find(|m| m.slug == market.get())
            .unwrap_or(&MARKETS[0])
    };
    view! {
        <article class="district-view"><Intro label="Global markets" title="Eleven markets, tested city by city" text="The United States and Canada form the first wave. Nine additional countries are candidates for separately approved local tests. The India-based founder would coordinate a US-based delivery team and local partners. Verify local supply, customer inquiries and merchant engagement in each city. Assess paid retention when an opted-in cohort becomes eligible."/>
            <nav class="dv-country-picker" aria-label="Choose a market">
                {[(0usize,2usize,"First wave"),(2,MARKETS.len(),"Conditional pipeline")].into_iter().map(|(from,to,wave)|view!{
                    <div class="dv-country-wave"><span>{wave}</span><div class="dv-market-nav">{MARKETS[from..to].iter().map(|m|view!{
                        <a href=format!("#/markets/{}",m.slug) class:chosen=move||selected().slug==m.slug aria-current=move||if selected().slug==m.slug {Some("page")}else{None}>{m.name}</a>
                    }).collect_view()}</div></div>
                }).collect_view()}
            </nav>
            {move||{
                let m=selected();
                let pipeline=!matches!(m.slug,"us"|"canada");
                let scenario=if pipeline {2}else{1};
                let media=allocation(m.media,scenario);
                let month=if m.slug=="us" {1}else{media.start};
                let local=m.local.map(|id|allocation(id,scenario));
                let merchant_id=m.media.replace("-media","-merchant");
                let merchant=pipeline.then(||allocation(&merchant_id,scenario));
                view!{
                <section class="dv-market-lead" class:dv-global-market=pipeline><div><span class="dv-label dv-proposed">{if pipeline {"Expansion option"}else{"First wave"}}" · M"{month}</span><h2>{m.name}</h2><p>{m.thesis}</p></div><aside><b>{m.stage}</b><p>{m.candidates}</p><span>"Illustrative candidates"</span></aside></section>
                {GROWTH_SIGNALS.iter().find(|item|item.slug==m.slug).map(|item|view!{<section class="dv-group dv-growth-signal"><span class="dv-label dv-verified">"Verified market context"</span><h2>{item.metric}</h2><p class="dv-sub">{item.period}</p><p>{item.finding}</p><p>{item.scope}</p><SourceLink href=item.url>{item.publisher}</SourceLink></section>})}
                <div class="dv-grid-two"><div class="dv-card"><h3>"Customer demand"</h3><p>{m.demand}</p></div><div class="dv-card"><h3>"Merchant recruitment"</h3><p>{m.supply}</p></div></div>
                <section class="dv-group"><h2>"Cost of the market test"</h2><p class="dv-sub">{if pipeline {"Illustrative expansion envelope in USD · optional country test"}else{"Illustrative base allocations in USD · included in the capital plan"}}</p>
                    <div class="dv-budget-row"><b>"Consumer media"</b><span>{media.display()}</span></div>
                    <div class="dv-budget-row"><b>"Localization and validation"</b><span>{local.as_ref().map(MarketAllocation::display).unwrap_or_else(||"Covered by the shared listings and local content lines.".to_owned())}</span></div>
                    {merchant.as_ref().map(|a|view!{<div class="dv-budget-row"><b>"Merchant interviews and onboarding"</b><span>{a.display()}</span></div>})}
                    {pipeline.then(||view!{<p class="dv-note"><strong>{usd(media.total()+local.as_ref().map_or(0.0,MarketAllocation::total)+merchant.as_ref().map_or(0.0,MarketAllocation::total))}" optional envelope. "</strong>"The default base allocates $0 here. Activate only after local quotes and a city-level test are approved and there is room under the total investment cap."</p>})}
                    {if m.slug=="us" {Some(view!{<p class="dv-note">"The US media line is a shared envelope. A second US test uses remaining allocation after Miami or requires an approved budget edit."</p>})}else{None}}
                    <a class="dv-link" href="#/capital-plan">"Inspect the monthly allocations"</a>
                </section>
                <section class="dv-group"><h2>"Local execution and decision"</h2><div class="dv-phases"><div class="dv-budget-row"><b>"Prepare"</b><span>{m.localization}</span></div><div class="dv-budget-row"><b>"Proceed"</b><span>{m.gate}</span></div><div class="dv-budget-row"><b>"Pause"</b><span>{m.stop}</span></div></div></section>}
            }}
        </article>
    }
}

fn inr(n: f64) -> String {
    format!("₹{}", usd(n).trim_start_matches('$'))
}

#[component]
pub fn GrowthTeam() -> impl IntoView {
    let cfg = assumptions();
    view! {
        <article class="district-view"><Intro label="Growth team" title="A proposed US-based growth team" text="The founder in India would hire US-based fractional contractors for directory quality, search acquisition and merchant outreach. Start with listings and technical SEO, then add editorial and paid campaign capacity once tracking works."/>
        <div class="dv-split dv-team-note"><div><span class="dv-label">"Founder-supplied"</span><h2>"Founder in India"</h2><p>"From India, the founder would set spending limits, review cash, listing accuracy, inquiries and merchant responses weekly with the US lead, and release hiring and media budgets at the pilot gates."</p></div><div><span class="dv-label dv-proposed">"Proposed operating model"</span><h2>"Coverage across time zones"</h2><p>"The proposed US listings specialist would handle first-wave merchant calls during North American business hours. The US paid acquisition specialist would own channel reporting, while the technical lead would check organic attribution. For each overseas release, name a local-language partner to verify listings, take calls during local hours and send outcomes to the US team. Share a written handover with the founder in India."</p></div></div>
        <section class="dv-group"><h2>"Hiring sequence"</h2><p class="dv-sub">"Proposed US fractional contractors · illustrative monthly retainers in USD"</p><div class="dv-phases">
        {cfg.lines.iter().filter(|l| matches!(l.id.as_str(), "seo" | "listings" | "paid" | "editor")).filter_map(|l|l.monthly_cost_range().map(|(currency,range)|(l,currency,range))).map(|(l,currency,range)|{
            let local_money=|n| if currency=="INR" {inr(n)} else {usd(n)};
            let planned_hours=l.hours_per_unit.map(|hours|format!(" · {hours:.0} hours per monthly retainer")).unwrap_or_default();
            let (deliverable,metric)=match l.id.as_str(){
                "seo"=>("Audit robots rules, canonicals, sitemap coverage and duplicate URLs. Verify that useful city-category pages can be crawled and indexed. Connect organic landing pages to customer contact events.","Indexable pages indexed and qualified contacts from organic landing pages."),
                "listings"=>("Deduplicate businesses by identity, phone and address. Confirm opening hours, service areas and holiday exceptions with merchants. Staff the first-wave North American shift and hand new regions to named local contacts.","Listing opt-ins, recently verified coverage, updates, and the share of merchants responding to qualified inquiries."),
                "editor"=>("Commission local source material, check service terminology and build city-category pages only where verified supply and useful local information support them.","Published pages passing editorial verification and qualified contacts per landing page."),
                _=>("Set up tagged campaigns, call routing, quote events and weekly reconciliation. Coordinate booked-job outcomes with the listings specialist.","Paid-search cost per qualified inquiry and merchant response by city and category. Track optional paid contribution separately."),
            };
            view!{<div class="dv-phase"><div><span class="dv-label dv-proposed">"Start · month "{l.start[1]}</span><h3>{l.name.clone()}</h3><b class="dv-cap">{format!("{}–{} / month",local_money(range[0]),local_money(range[1]))}</b></div><div><dl class="dv-dl"><dt>"Deliverables"</dt><dd>{deliverable}</dd><dt>"Metric owned"</dt><dd>{metric}</dd><dt>"Base retainer"</dt><dd>{format!("{} per month{} · unquoted assumption",if l.currency=="INR"{inr(l.cost)}else{usd(l.cost)},planned_hours)}</dd></dl></div></div>}
        }).collect_view()}</div></section>
        <section class="dv-group"><h2>"US compensation benchmarks"</h2><p>"The US Bureau of Labor Statistics reports May 2025 national employee wages for comparable work. The proposed roles bundle services into fractional monthly contracts. Obtain a US contractor quote for the hours and deliverables before committing funds."</p>
        <div class="dv-phases">
          <div class="dv-budget-row"><b>"Technical delivery"</b><span>"Web developers · $92,650 median annual wage. "<SourceLink href=BLS_WEB>"BLS web developers"</SourceLink></span></div>
          <div class="dv-budget-row"><b>"Paid search and research"</b><span>"Market research analysts · $78,760 median annual wage. "<SourceLink href=BLS_MARKETING>"BLS market research analysts"</SourceLink></span></div>
          <div class="dv-budget-row"><b>"Editorial production"</b><span>"Editors · $77,920 median annual wage. "<SourceLink href=BLS_EDITOR>"BLS editors"</SourceLink></span></div>
          <div class="dv-budget-row"><b>"Merchant contact"</b><span>"Customer service representatives · $21.53 median hourly wage. "<SourceLink href=BLS_SERVICE>"BLS customer service representatives"</SourceLink></span></div>
        </div></section>
        </article>
    }
}

const FOUNDER_INPUTS: [(&str, &str); 6] = [
    (
        "Identity and company",
        "Confirm the founder’s biography, legal entity, jurisdiction, ownership, staffing and the approved public domain and launch plan for Relevant Search Directory.",
    ),
    (
        "Capital and terms",
        "Confirm the investment instrument, terms and receipt date. Document opening cash, liabilities, operating reserve and expected collections.",
    ),
    (
        "Operating evidence",
        "Provide dated listing opt-ins, last verification dates, unique qualified inquiries, merchant replies and booked work. Document optional paid sales, collections and eligible renewals separately.",
    ),
    (
        "Hiring and market costs",
        "Obtain US contractor quotes for hours, scope, availability and service terms. Confirm a primary city, local-language partner, local-currency media and delivery quotes, payment terms and founder–US handover coverage for each activation.",
    ),
    (
        "Merchant offer",
        "Set basic listing terms after the six-month launch. Approve paid opt-in and rank eligibility, monthly ownership, auction rules, invoice currency and the website package’s deliverables, service cost and contract.",
    ),
    (
        "Pilot decision thresholds",
        "Set thresholds for active verified coverage, inquiry cost and merchant response. Define renewal eligibility for paid customers.",
    ),
];

pub(crate) fn configured_recipient() -> Option<String> {
    let recipient = assumptions().investor_inquiry_recipient.as_deref()?.trim();
    let (name, domain) = recipient.split_once('@')?;
    let valid = !name.is_empty()
        && !domain.is_empty()
        && !domain.contains('@')
        && recipient
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '@' | '_' | '+' | '-'));
    valid.then(|| recipient.to_owned())
}

fn encoded(value: &str) -> String {
    let mut out = String::new();
    for b in value.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
            out.push(char::from(b));
        } else {
            use std::fmt::Write;
            let _ = write!(out, "%{b:02X}");
        }
    }
    out
}

fn investor_email(address: String) -> impl IntoView {
    let href = format!("mailto:{address}");
    view! { <p class="dv-public-contact">"Investor contact · "<a class="dv-link" href=href>{address}</a></p> }
}

#[component]
fn Inquiry() -> impl IntoView {
    let topic = RwSignal::new("Pilot diligence".to_owned());
    let message = RwSignal::new(String::new());
    let preview = RwSignal::new(false);
    let recipient = configured_recipient();
    let configured = recipient.is_some();
    view! {
        <section class="dv-group dv-inquiry"><span class="dv-label">{if configured{"Founder contact configured"}else{"Preview mode"}}</span><h2>"Investor inquiries"</h2>
        <p>{if configured{"Choose a topic and prepare an email for the founder."}else{"Choose a topic and preview your inquiry here."}}</p>
        {recipient.clone().map(investor_email)}
        <div class="dv-form"><label>"Topic"<select aria-label="Topic" on:change=move|e|{topic.set(event_target_value(&e));preview.set(false);}><option>"Pilot diligence"</option><option>"Capital plan"</option><option>"Market expansion"</option><option>"Founder meeting"</option></select></label>
        <label>"Your question"<textarea rows="3" placeholder="What would you like to review with the founder?" on:input=move|e|{message.set(event_target_value(&e));preview.set(false);}></textarea></label></div>
        <button class="dv-primary" type="button" on:click=move |_|preview.set(true)>"Preview inquiry"</button>
        {move||preview.get().then(||{
          let address=recipient.clone(); let text=message.get();
          let question=if text.trim().is_empty(){format!("I would like to discuss {} for Relevant Search Directory.",topic.get().to_lowercase())}else{text};
          let subject=format!("Relevant Search Directory investment inquiry — {}",topic.get());
          let href=address.as_ref().map(|a|format!("mailto:{}?subject={}&body={}",a,encoded(&subject),encoded(&question)));
          view!{<div class="dv-preview" role="status"><b>{subject}</b><p>{question}</p>{href.map(|url|view!{<a class="dv-link" href=url>"Open email draft"</a>})}
          {(!configured).then(||view!{<small>"Local preview only. No recipient is configured and no message was sent."</small>})}</div>}
        })}
        </section>
    }
}

#[component]
pub fn Evidence() -> impl IntoView {
    view! {
        <article class="district-view"><Intro label="Evidence" title="Sources and assumptions" text="Review the Miami pilot’s local supply data, the primary sources behind four international candidates, the founder’s commercial proposal and the assumptions behind the cash plan. Registry growth informs the shortlist. Verified listing coverage, qualified inquiries and merchant responses guide the initial city tests."/>
            <section class="dv-register" aria-label="Evidence register">
                <div><span class="dv-label dv-verified">"Verified local data"</span><section><h2>"Miami-Dade County · 870 private establishments"</h2><p class="dv-sub">"US Bureau of Labor Statistics · Q2 2026"</p><p>"The county reported 870 private establishments in residential plumbing, heating and air-conditioning contracting. The pilot must identify operators who actually offer plumbing repairs, serve the chosen neighborhoods and will join the directory."</p><div class="dv-inline-links"><SourceLink href=MIAMI_QCEW>"QCEW county data · CSV"</SourceLink><SourceLink href=QCEW_TRADES>"Industry definition · 238221"</SourceLink></div></section></div>
                {GROWTH_SIGNALS.iter().map(|item|view!{<div><span class="dv-label dv-verified">"Verified market data"</span><section><h2>{item.name}" · "{item.metric}</h2><p class="dv-sub">{item.period}</p><p>{item.finding}" "{item.scope}</p><SourceLink href=item.url>{item.publisher}</SourceLink></section></div>}).collect_view()}
                <div><span class="dv-label">"Founder-supplied"</span><section><h2>"Operating location and commercial intent"</h2><p>"The founder is based in India and seeks funding for a global directory under the Relevant Search Directory brand. The founder set a total investment cap of "{usd(assumptions().investment_cap)}" and proposes a US-based growth team. The United States and Canada are the first proposed customer markets. Basic listings are free for launch months 1–"{assumptions().free_listing_months}". Merchants can opt into sponsored positions in actively marketed categories or the independent "{usd(assumptions().website_package_price)}" monthly website and active marketing package from month one. Basic listing terms after the launch period are open."</p></section></div>
                <div><span class="dv-label dv-proposed">"Proposed"</span><section><h2>"Monthly inventory and market entry"</h2><p>"Three positions per marketed city-category, fixed launch prices, later auctions, the team design and market gates describe planned operations. Nine additional countries are conditional discovery candidates. Local operating partners, quotes and customer demand require validation in each."</p><a class="dv-link" href="#/markets">"Review the market plans"</a></section></div>
                <div><span class="dv-label dv-illustrative">"Illustrative"</span><section><h2>"Costs, cash and unit economics"</h2><p>"Financial defaults are dated planning inputs. The twelve-month budget counts each active spending line once, includes a reserve and credits expected collections. If the model needs more cash than the founder’s cap, the excess remains unfunded. Calculator scenarios are hypothetical. Dated founder financials, vendor quotes and a current FX quote are still needed."</p><div class="dv-inline-links"><a class="dv-link" href="#/capital-plan">"Open the cash plan"</a><a class="dv-link" href="data/assumptions.json" download="assumptions.json">"Download model assumptions"</a><SourceLink href=BLS_MARKETING>"US wage context · BLS, May 2025"</SourceLink></div></section></div>
                <div><span class="dv-label">"Design reference"</span><section><h2>"Interactive atlas format"</h2><p>"The Saber ecosystem demo informed district navigation, guided exploration, shareable views and the investor calculator."</p><div class="dv-inline-links"><SourceLink href="https://wolfbreed1829.github.io/saber-ecosystem-demo/">"Explore the Saber reference"</SourceLink><SourceLink href="https://github.com/wolfbreed1829/saber-ecosystem-demo">"Saber GitHub repository"</SourceLink></div></section></div>
            </section>
            <section class="dv-group"><h2>"Founder checklist before public release"</h2><div class="dv-checklist">{FOUNDER_INPUTS.iter().map(|(title,desc)|view!{<details class="dv-details"><summary>{*title}</summary><p>{*desc}</p></details>}).collect_view()}</div></section>
            <Inquiry/>
        </article>
    }
}

#[component]
pub fn InvestorBrief() -> impl IntoView {
    let cfg = assumptions();
    let prices = cfg.rank_prices;
    let evidence = [
        (
            "Dubai Chambers",
            "Dubai chamber membership rose 13.2% in 2025.",
        ),
        (
            "Singapore ACRA",
            "The live register grew by 1,756 entities in October 2026.",
        ),
        (
            "Egypt investment ministry",
            "H1 2026 company formations rose about 20% year over year.",
        ),
        (
            "Saudi commerce ministry",
            "Individual establishments grew 18% over five years through Q2 2026.",
        ),
    ];
    view! {
        <article class="district-view dv-brief">
            <div class="dv-print-tools"><a class="dv-link" href="#/refer">"Refer an investor"</a><a class="dv-link" href="./assets/investor-brief.pdf" download="Relevant-Search-Directory-Investor-Brief.pdf">"Download base-case PDF"</a><button type="button" class="dv-primary" on:click=move |_|{if let Some(w)=web_sys::window(){let _=w.print();}}>"Print or save PDF"</button></div>
            <section class="dv-brief-sheet">
                <div class="dv-brief-mast"><span class="dv-eyebrow">"Relevant Search Directory"</span><span>"Investor brief · "{crate::finance::current_scenario}" case"</span></div>
                <header class="dv-brief-hero"><div><span class="dv-micro">"Proposed launch · Miami plumbing"</span><h1>"Which plumber can take the job?"</h1><p>"A Miami homeowner has a leaking sink. Search can return a list of plumbers. The harder question is who serves that address, answers the phone and can take the repair today."</p></div><img src="./assets/miami-service.webp" width="400" height="285" alt="Illustrative scene of a service worker beside a van"/></header>
                <section class="dv-brief-block"><h2>"The business proposition"</h2><p>"Relevant Search Directory would verify each merchant’s hours, service area and contact route, then trace a customer’s call or quote request to a merchant reply. Local businesses could buy a sponsored position in a category the team actively markets."</p><p class="dv-brief-local-data"><b>"Local evidence · "</b>"Miami-Dade County had 870 private residential plumbing, heating and air-conditioning establishments in Q2 2026. The pilot must verify which serve local plumbing customers and will participate. "<SourceLink href=MIAMI_QCEW>"BLS county data"</SourceLink></p></section>
                <section class="dv-brief-block dv-funding-block"><div class="dv-brief-section-name"><span class="dv-micro">"Illustrative operating plan · USD"</span><h2>"What the investment funds"</h2></div>
                    <div class="dv-brief-amounts">
                        <div><span>"Investment requested"</span><strong>{move||usd(current_summary().investment_request())}</strong></div>
                        <div><span>"12-month operating spend"</span><strong>{move||usd(current_summary().total_spend)}</strong></div>
                        <div><span>"Minimum cash reserve"</span><strong>{move||usd(current_summary().reserve)}</strong></div>
                    </div>
                    <p>{move||format!("The first 90 days account for {} of operating spend. The founder in India would direct a proposed US contractor team covering search, paid acquisition, listings and editorial work.",usd(current_summary().pilot_spend))}</p>
                    {move||(crate::finance::current_scenario()=="Base").then(||view!{<p>{format!("The base plan funds the editor in {}, local content in {} and US media in {}.",allocation("editor",1).window(),allocation("content",1).window(),allocation("us-media",1).window())}</p>})}
                    <p class="dv-brief-callout"><strong>{format!("The founder caps total investment at {}. ",usd(cfg.investment_cap))}</strong>{move||{let s=current_summary();if s.unfunded_amount()>0.0 {
                        format!("This scenario requires {} including reserve, leaving {} unfunded. Defer spending or collect revenue before release.",usd(s.funding_gap),usd(s.unfunded_amount()))
                    }else{format!("The modeled request preserves the reserve for {} full months. Financing instrument and terms await agreement.",s.reserve_runway())}}}</p>
                </section>
                <section class="dv-brief-block"><h2>"How merchants participate"</h2><div class="dv-brief-offers">
                    <div><b>"Free basic listing"</b><p>{format!("Launch months 1–{} cover a merchant’s basic listing. Subsequent terms are open.",cfg.free_listing_months)}</p></div>
                    <div><b>"Sponsored position"</b><p>{format!("From month one in an actively marketed city-category. Proposed ranks are {}, {} and {} per month, or {} when sold out.",usd(prices[0]),usd(prices[1]),usd(prices[2]),usd(prices.iter().sum()))}</p></div>
                    <div><b>"Website and active marketing"</b><p>{format!("An independent {} monthly service from month one, available with any rank or a free listing. Delivery scope awaits confirmation.",usd(cfg.website_package_price))}</p></div>
                </div></section>
                <div class="dv-brief-action dv-brief-first-decision"><span class="dv-micro">"First investment decision"</span><h3>"Day 90 · release, extend or pause"</h3><p>"Review verified listing coverage, qualified inquiries, merchant replies and actual costs. The founder can release a second test, extend Miami to fill evidence gaps, or pause paid search."</p></div>
                <div class="dv-page-number"><a href="https://wolfbreed1829.github.io/relevant-search-directory/#/investor">"Open the interactive investor atlas"</a><span>"Investment proposal · 1 / 2"</span></div>
            </section>
            <section class="dv-brief-sheet dv-brief-second">
                <div class="dv-brief-mast"><span class="dv-eyebrow">"Relevant Search Directory"</span><span>"Investor brief · pilot diligence"</span></div>
                <header class="dv-brief-title"><span class="dv-micro">"Proposed day-90 decision"</span><h2>"What would justify a second test?"</h2><p>"Release one further city-category only if current listings can serve the demand, qualified inquiries stay inside an agreed cost ceiling and merchants respond. Set the thresholds before spending."</p></header>
                <div class="dv-brief-timeline">
                    <div><span>"Days 1–30"</span><h3>"Verify supply"</h3><p>"Capture merchant opt-ins, last-checked hours, service radius and working contact routes."</p></div>
                    <div><span>"Days 31–60"</span><h3>"Trace demand"</h3><p>"Run bounded paid and organic cohorts. Record unique qualified inquiries and merchant replies."</p></div>
                    <div><span>"Days 61–90"</span><h3>"Decide on spend"</h3><p>"Compare actual costs, answered inquiries and booked jobs. Repeat an inconclusive test or pause costly terms."</p></div>
                </div>
                <section class="dv-brief-block dv-investor-receipt"><h2>"What the investor would receive"</h2><p>"A dated merchant roster showing opt-ins and current listings, a source-tagged inquiry log with merchant outcomes, and actual spend against the cap. A separate paid cohort would report purchases, cash collected and renewals among eligible buyers."</p></section>
                <section class="dv-brief-block"><h2>"One pilot, eleven country plans"</h2><p>{format!("The United States and Canada form the first wave. Tampa HVAC is a possible US replication. The Canadian base test allocates {} for media and {} for local validation. Nine optional discovery tests have zero base spend.",base_line_total("ca-media"),base_line_total("ca-local"))}</p>
                    <div class="dv-envelope-grid">{[("United Kingdom","uk"),("Germany","de"),("India","in"),("Australia","au"),("Brazil","br"),("United Arab Emirates","ae"),("Singapore","sg"),("Egypt","eg"),("Saudi Arabia","sa")].into_iter().map(|(name,id)|view!{<div><span>{name}</span><b>{optional_envelope(id)}</b></div>}).collect_view()}</div>
                    <p class="dv-fine">"Each proposed test covers local media, verification and merchant outreach. The founder would authorize markets individually within the cap or against actual collections."</p></section>
                <section class="dv-brief-block dv-source-block"><h2>"Verified context for market selection"</h2><div class="dv-brief-proof">{GROWTH_SIGNALS.iter().zip(evidence).map(|(item,(label,metric))|view!{<div><SourceLink href=item.url>{label}</SourceLink><p>{metric}</p></div>}).collect_view()}</div>
                <p class="dv-fine">"These public figures measure chamber members or registered businesses. The founder still needs to document product readiness, merchant demand, contractor quotes and investment terms."</p></section>
                <div class="dv-brief-action"><span class="dv-micro">"Investor discussion"</span><h3>"Review the pilot before committing capital"</h3><p>"Request the proposed spending schedule, agree the day-90 thresholds and review the financing terms with the founder."</p>{configured_recipient().map(investor_email)}<a class="dv-link" href="https://wolfbreed1829.github.io/relevant-search-directory/#/conversation">"Open the investor discussion"</a></div>
                <div class="dv-page-number"><a href="https://wolfbreed1829.github.io/relevant-search-directory/#/conversation">"Discuss the pilot with the founder"</a><span>"Pilot and evidence · 2 / 2"</span></div>
            </section>
        </article>
    }
}
