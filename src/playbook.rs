use leptos::prelude::*;

enum Shift {
    Joint {
        eastern: &'static str,
        local: &'static str,
    },
    LocalPartner {
        local: &'static str,
    },
}

impl Shift {
    fn worksheet(&self, city: &str) -> String {
        match self {
            Self::Joint { eastern, local } => format!(
                "On January 14, 2027, the US outreach lead and local reviewer can call together at {eastern} US Eastern time ({local} in {city}). They record coverage, merchant consent and both contact-test IDs."
            ),
            Self::LocalPartner { local } => format!(
                "On January 14, 2027, the local reviewer calls at {local} in {city} and leaves the merchant’s reply and contact-test IDs in the shared queue. The US team reviews the results at 9:00 am Eastern that day. A follow-up request goes into the next local shift."
            ),
        }
    }
}

struct MarketSource {
    slug: &'static str,
    country: &'static str,
    name: &'static str,
    href: &'static str,
    method: &'static str,
    shift: Shift,
}

const US: MarketSource = MarketSource {
    slug: "us",
    country: "United States",
    shift: Shift::Joint {
        eastern: "10:00 am",
        local: "10:00 am Eastern",
    },
    name: "US Census Bureau · County Business Patterns",
    href: "https://www.census.gov/programs-surveys/cbp.html",
    method: "Use county or ZIP-level industry counts to size the pool of employers. Check the service each contractor offers, since an industry group can include several trades.",
};
const CANADA: MarketSource = MarketSource {
    slug: "canada",
    country: "Canada",
    shift: Shift::Joint {
        eastern: "10:00 am",
        local: "10:00 am Eastern",
    },
    name: "Statistics Canada · Canadian Business Counts, June 2026",
    href: "https://www150.statcan.gc.ca/t1/tbl1/en/tv.action?pid=3310117601",
    method: "Select the census subdivision and industry in the employer-location table. Confirm the locations that serve the city and approach independent operators separately.",
};

const UK: MarketSource = MarketSource {
    slug: "uk",
    country: "United Kingdom",
    shift: Shift::Joint {
        eastern: "9:00 am",
        local: "2:00 pm GMT",
    },
    name: "Office for National Statistics · UK business counts, 2026",
    href: "https://www.ons.gov.uk/releases/ukbusinessactivitysizeandlocation2026",
    method: "Use industry and local-unit counts to frame the regional employer pool. Build the city roster through merchant callbacks, recording service postcodes and the dispatch number.",
};
const GERMANY: MarketSource = MarketSource {
    slug: "germany",
    country: "Germany",
    shift: Shift::Joint {
        eastern: "9:00 am",
        local: "3:00 pm CET",
    },
    name: "Destatis · Business register",
    href: "https://www.destatis.de/EN/Themes/Economic-Sectors-Enterprises/Enterprises/Business-Register/Tables/business-register.html",
    method: "Use Destatis sector totals for background. The local researcher then assembles a city roster and confirms each operator’s trade and service area directly.",
};
const INDIA: MarketSource = MarketSource {
    slug: "india",
    country: "India",
    shift: Shift::LocalPartner {
        local: "11:00 am IST",
    },
    name: "Ministry of MSME · Udyam registration verification",
    href: "https://udyamregistration.gov.in/PrintUdyamApplication.aspx",
    method: "Ask owners with Udyam registration to share their identifier and cross-check enterprise details. Independently verify the neighbourhoods, brands and appointment slots each operator serves.",
};
const AUSTRALIA: MarketSource = MarketSource {
    slug: "australia",
    country: "Australia",
    shift: Shift::LocalPartner {
        local: "11:30 am AEST",
    },
    name: "Australian Business Register · ABN Lookup",
    href: "https://abr.business.gov.au/FAQ/ABNLookup",
    method: "Check a supplied ABN against the registered name, status and main business postcode. Call each operator to confirm the dispatch contact and suburbs actually served.",
};
const ADELAIDE: MarketSource = MarketSource {
    shift: Shift::LocalPartner { local: "noon ACDT" },
    ..AUSTRALIA
};
const BRAZIL: MarketSource = MarketSource {
    slug: "brazil",
    country: "Brazil",
    shift: Shift::Joint {
        eastern: "10:00 am",
        local: "noon Brasília time",
    },
    name: "IBGE · Cadastro Central de Empresas",
    href: "https://www.ibge.gov.br/estatisticas/economicas/comercio/9016-estatisticas-do-cadastro-central-de-empresas.html",
    method: "Use CEMPRE’s municipality and economic-activity statistics to frame the local business pool. Build a fresh merchant roster and verify operating hours in Portuguese.",
};
const UAE: MarketSource = MarketSource {
    slug: "uae",
    country: "United Arab Emirates",
    shift: Shift::LocalPartner {
        local: "2:00 pm Gulf Standard Time",
    },
    name: "UAE Government · Verify business licences",
    href: "https://u.ae/en/information-and-services/business/important-digital-services/inquire-about-licences-names-and-activities",
    method: "Use the government’s licence-search links for the operator’s emirate. Match the trading name and activity, then ask which communities the dispatch team actually covers.",
};
const SINGAPORE: MarketSource = MarketSource {
    slug: "singapore",
    country: "Singapore",
    shift: Shift::LocalPartner {
        local: "11:00 am Singapore time",
    },
    name: "Accounting and Corporate Regulatory Authority · Bizfile entity search",
    href: "https://www.acra.gov.sg/resources/guides-forms/using-bizfiles-search-functions/",
    method: "Check the entity name or UEN in Bizfile and compare the registered details with the merchant’s own dispatch contacts. Confirm estate-level service coverage directly.",
};
const EGYPT: MarketSource = MarketSource {
    slug: "egypt",
    country: "Egypt",
    shift: Shift::Joint {
        eastern: "9:00 am",
        local: "4:00 pm Cairo time",
    },
    name: "CAPMAS · Egyptian Economic Census 2022/2023",
    href: "https://metadata.capmas.gov.eg/en/index.php/catalog/821",
    method: "Use governorate and activity statistics to frame the size of the sector. Have an Arabic-speaking reviewer build a current city roster and verify services with owners.",
};
const SAUDI: MarketSource = MarketSource {
    slug: "saudi-arabia",
    country: "Saudi Arabia",
    shift: Shift::Joint {
        eastern: "8:00 am",
        local: "4:00 pm Arabia Standard Time",
    },
    name: "Saudi Ministry of Commerce · Commercial registration data",
    href: "https://my.gov.sa/en/services/18443",
    method: "Use the Ministry’s commercial-registration inquiry to cross-check a business’s registered name, city and activity. Confirm the local dispatcher and hours separately.",
};

const SOURCES: &[&MarketSource] = &[
    &US, &CANADA, &UK, &GERMANY, &INDIA, &AUSTRALIA, &BRAZIL, &UAE, &SINGAPORE, &EGYPT, &SAUDI,
];

pub const MARKET_COUNT: usize = SOURCES.len();

struct Candidate {
    label: &'static str,
    city: &'static str,
    source: &'static MarketSource,
    field_check: &'static str,
    page_check: &'static str,
}

const CANDIDATES: &[Candidate] = &[
    Candidate {
        label: "Miami · Plumbers",
        city: "Miami",
        source: &US,
        field_check: "Ask dispatchers which Miami ZIP codes they serve after hours and when someone can take a call.",
        page_check: "Distinguish an open office from a crew accepting emergency work. Verify both against a merchant callback.",
    },
    Candidate {
        label: "Tampa · HVAC contractors",
        city: "Tampa",
        source: &US,
        field_check: "Ask whether each contractor accepts same-day cooling repairs in the selected Tampa ZIP codes.",
        page_check: "Show repair coverage separately from installation appointments. Test the after-hours dispatcher number.",
    },
    Candidate {
        label: "Toronto · Plumbers",
        city: "Toronto",
        source: &CANADA,
        field_check: "Ask which Toronto postal areas each plumber serves and whether an after-hours call reaches a dispatcher.",
        page_check: "Show city and service-area boundaries. Ask a local reviewer to test the emergency and scheduled-service wording.",
    },
    Candidate {
        label: "Ottawa · HVAC contractors",
        city: "Ottawa",
        source: &CANADA,
        field_check: "Ask which heating repairs merchants handle and which languages a caller can use with the dispatcher.",
        page_check: "Test English and French service terms with a local reviewer. Publish a language option only when someone can handle the inquiry.",
    },
    Candidate {
        label: "Manchester · Emergency plumbers",
        city: "Manchester",
        source: &UK,
        field_check: "Ask which postcodes are covered after hours, whether a call-out fee applies and who answers the emergency number.",
        page_check: "Have a local reviewer complete a boiler-leak or pipe-burst enquiry and check that the landing page distinguishes urgent calls from booked visits.",
    },
    Candidate {
        label: "Birmingham · Independent garages",
        city: "Birmingham",
        source: &UK,
        field_check: "Confirm the workshop entrance, vehicle types serviced and which repairs require an advance appointment.",
        page_check: "Test a vehicle repair enquiry against the listed telephone number. Show reception and workshop hours separately when the garage distinguishes them.",
    },
    Candidate {
        label: "Hamburg · Heating contractors",
        city: "Hamburg",
        source: &GERMANY,
        field_check: "Ask each Betrieb which Stadtteile its Heizungsnotdienst serves and whether emergency calls reach a staffed dispatcher.",
        page_check: "A German-speaking reviewer checks the difference between boiler maintenance and an urgent heating failure, then tests the call path.",
    },
    Candidate {
        label: "Leipzig · Auto workshops",
        city: "Leipzig",
        source: &GERMANY,
        field_check: "Confirm the Kfz-Werkstatt address, supported vehicle types, local opening hours and whether customers need a Termin.",
        page_check: "Have the reviewer submit a repair enquiry in German and confirm that the workshop can reply during the published service window.",
    },
    Candidate {
        label: "Bengaluru · AC repair",
        city: "Bengaluru",
        source: &INDIA,
        field_check: "Confirm serviceable PIN codes, accepted AC brands, visit fees and the dispatcher’s supported languages.",
        page_check: "Test a breakdown enquiry in the customer’s preferred language. Separate an available callback from an available technician visit.",
    },
    Candidate {
        label: "Pune · Appliance repair",
        city: "Pune",
        source: &INDIA,
        field_check: "Check appliance types, brand coverage and which Pune neighbourhoods the technician can visit within the advertised hours.",
        page_check: "Ask a local reviewer to submit a refrigerator repair request with a PIN code, then trace the service appointment back to the listing.",
    },
    Candidate {
        label: "Brisbane · Emergency electricians",
        city: "Brisbane",
        source: &AUSTRALIA,
        field_check: "Confirm suburbs covered, emergency dispatch availability and any after-hours call-out charge directly with the electrician.",
        page_check: "Test a telephone enquiry through a Brisbane number. Describe actual response coverage and retain the contact-test record.",
    },
    Candidate {
        label: "Adelaide · After-hours plumbers",
        city: "Adelaide",
        source: &ADELAIDE,
        field_check: "Check the service radius, rostered times and which urgent jobs each plumber accepts on evenings and weekends.",
        page_check: "Use Adelaide local time for opening hours and test a callback from a local phone. Confirm the customer can identify the trade’s dispatch number.",
    },
    Candidate {
        label: "São Paulo · Encanadores",
        city: "São Paulo",
        source: &BRAZIL,
        field_check: "Ask in Portuguese which bairros the encanador serves, when urgent calls are answered and how the business confirms a booking.",
        page_check: "Test an orçamento request with the neighbourhood and service type. Verify the contact channel with the merchant before publishing.",
    },
    Candidate {
        label: "Curitiba · Oficinas mecânicas",
        city: "Curitiba",
        source: &BRAZIL,
        field_check: "Confirm the workshop’s bairro, services, opening hours and whether customers can arrive without an agendamento.",
        page_check: "A Portuguese-speaking reviewer asks for a repair estimate and identifies who receives the enquiry during the stated hours.",
    },
    Candidate {
        label: "Dubai · AC repair",
        city: "Dubai",
        source: &UAE,
        field_check: "Confirm which Dubai communities each repair team serves, its call-out charge and the languages available for appointments.",
        page_check: "Test an urgent AC repair request in a covered community and verify building-access details with the dispatcher.",
    },
    Candidate {
        label: "Abu Dhabi · Plumbers",
        city: "Abu Dhabi",
        source: &UAE,
        field_check: "Ask which neighbourhoods the plumber serves, when urgent calls are answered and whether building access must be arranged.",
        page_check: "Have a local reviewer submit a leak enquiry and confirm the service window, callback and quoted call-out terms.",
    },
    Candidate {
        label: "Singapore · Air-con servicing in Tampines",
        city: "Tampines, Singapore",
        source: &SINGAPORE,
        field_check: "Verify the Tampines blocks and postcodes served, service packages offered and the languages supported by the booking line.",
        page_check: "Test a scheduled air-con servicing enquiry and confirm it reaches the operator covering the selected estate.",
    },
    Candidate {
        label: "Singapore · Appliance repair in Jurong East",
        city: "Jurong East, Singapore",
        source: &SINGAPORE,
        field_check: "Check appliance and brand coverage, visit fees and appointment slots for a Jurong East address.",
        page_check: "Trace one repair request from the local category page to the business and confirm the booking details with its dispatcher.",
    },
    Candidate {
        label: "Cairo · AC repair",
        city: "Cairo",
        source: &EGYPT,
        field_check: "An Arabic-speaking reviewer verifies Cairo service districts, supported AC types and technician availability.",
        page_check: "Test an Arabic repair request and check the right-to-left form, local telephone routing and merchant acknowledgement.",
    },
    Candidate {
        label: "Alexandria · Appliance repair",
        city: "Alexandria",
        source: &EGYPT,
        field_check: "Confirm the appliance brands, residential districts and appointment windows served by each repair operator.",
        page_check: "Test a refrigerator repair enquiry in Arabic, including a usable address and the merchant’s response.",
    },
    Candidate {
        label: "Riyadh · Electricians",
        city: "Riyadh",
        source: &SAUDI,
        field_check: "Confirm the Riyadh districts covered, emergency call-out availability and services accepted by each electrician.",
        page_check: "Verify the Arabic service wording and complete a phone test with an operator serving the selected district.",
    },
    Candidate {
        label: "Jeddah · AC repair",
        city: "Jeddah",
        source: &SAUDI,
        field_check: "Check service neighbourhoods, AC brands, repair fees and who covers the merchant’s advertised callback window.",
        page_check: "Test a cooling-fault enquiry on a local phone. Verify that Arabic and any advertised English support reach staffed channels.",
    },
];

#[derive(Clone, Copy, Default)]
struct Entry {
    verified: u16,
    merchants: u16,
    call: bool,
    quote: bool,
}

impl Entry {
    fn passed(self) -> usize {
        [
            self.verified >= 8,
            self.merchants >= 3,
            self.call,
            self.quote,
        ]
        .into_iter()
        .filter(|passed| *passed)
        .count()
    }
}

#[component]
pub fn Playbook(#[prop(optional)] market: Option<Signal<String>>) -> impl IntoView {
    let selected = RwSignal::new(0usize);
    let entries = RwSignal::new([Entry::default(); CANDIDATES.len()]);
    if let Some(market) = market {
        Effect::new(move |_| {
            let slug = market.get();
            let first_candidate = CANDIDATES
                .iter()
                .position(|candidate| candidate.source.slug == slug)
                .unwrap_or(0);
            selected.set(first_candidate);
        });
    }
    let candidate = move || &CANDIDATES[selected.get()];
    let entry = move || entries.with(|rows| rows[selected.get()]);
    let checked_count = move || entry().passed();

    view! {
        <section class="market-playbook" aria-labelledby="screen-title">
            <div class="screen-heading">
                <div>
                    <span class="screen-kicker">"Proposed entry criteria"</span>
                    <h2 id="screen-title">"Screen a city and category"</h2>
                    <p>{format!("Compare {} illustrative city-category pairs across {} countries. Each candidate starts with an empty worksheet.", CANDIDATES.len(), MARKET_COUNT)}</p>
                </div>
                <label class="screen-selector">
                    <span>"Candidate market"</span>
                    <select aria-label="Candidate market" prop:value=move || selected.get().to_string()
                        on:change=move |ev| {
                            if let Ok(index) = event_target_value(&ev).parse::<usize>()
                                && index < CANDIDATES.len() {
                                selected.set(index);
                            }
                        }>
                        {SOURCES.iter().map(|source| view! {
                            <optgroup label=source.country>
                                {CANDIDATES.iter().enumerate().filter(|(_,candidate)|candidate.source.slug==source.slug).map(|(i,candidate)|view!{
                                    <option value=i.to_string()>{candidate.label}</option>
                                }).collect_view()}
                            </optgroup>
                        }).collect_view()}
                    </select>
                </label>
            </div>
            <div class="screen-method">
                <div>
                    <h3>"Where to find candidates"</h3>
                    <p>{move || candidate().source.method}</p>
                    <a href=move || candidate().source.href target="_blank" rel="noopener noreferrer">
                        {move || candidate().source.name}
                    </a>
                </div>
                <div>
                    <h3>{move || format!("What to verify in {}", candidate().city)}</h3>
                    <p>{move || candidate().field_check}</p>
                    <p>{move || candidate().page_check}</p>
                </div>
            </div>
            <div class="screen-gate">
                <div class="screen-requirements">
                    <h3>"Before funding a traffic test"</h3>
                    <label class="screen-row">
                        <span><strong>"Verified listings"</strong><small>"At least 8 distinct businesses with hours and service areas checked in the past 30 days."</small></span>
                        <input type="number" step="1" min="0" max="65535" inputmode="numeric"
                            aria-label="Verified listing count" prop:value=move || entry().verified.to_string()
                            on:input=move |ev| {
                                let value = event_target_value(&ev).parse().unwrap_or(0);
                                entries.update(|rows| rows[selected.get_untracked()].verified = value);
                            }/>
                    </label>
                    <label class="screen-row">
                        <span><strong>"Interested merchants"</strong><small>"At least 3 eligible operators respond to the free listing invitation and agree to a verification callback."</small></span>
                        <input type="number" step="1" min="0" max="65535" inputmode="numeric"
                            aria-label="Interested merchant count" prop:value=move || entry().merchants.to_string()
                            on:input=move |ev| {
                                let value = event_target_value(&ev).parse().unwrap_or(0);
                                entries.update(|rows| rows[selected.get_untracked()].merchants = value);
                            }/>
                    </label>
                    <label class="screen-row">
                        <span><strong>"Test call attributed"</strong><small>"A merchant confirms receipt and the operator traces the call to its source."</small></span>
                        <input type="checkbox" prop:checked=move || entry().call
                            on:change=move |ev| {
                                let checked = event_target_checked(&ev);
                                entries.update(|rows| rows[selected.get_untracked()].call = checked);
                            }/>
                    </label>
                    <label class="screen-row">
                        <span><strong>"Test quote attributed"</strong><small>"The form reaches the right business and creates one traceable inquiry record."</small></span>
                        <input type="checkbox" prop:checked=move || entry().quote
                            on:change=move |ev| {
                                let checked = event_target_checked(&ev);
                                entries.update(|rows| rows[selected.get_untracked()].quote = checked);
                            }/>
                    </label>
                </div>
                <aside class="screen-decision" aria-live="polite" aria-atomic="true">
                    <span>"Illustrative screening result"</span>
                    <strong class="screen-score">{move || format!("{} / 4", checked_count())}</strong>
                    <progress aria-label="Entry checks met" max="4" value=move || checked_count().to_string()></progress>
                    <h3>{move || if checked_count() == 4 { "Ready for founder review" } else { "Keep validating" }}</h3>
                    <p>{move || if checked_count() == 4 {
                        "Give the founder the verification log, merchant replies and test IDs before requesting a capped traffic test. At day 90, review verified listings, attributed inquiries and merchant responses."
                    } else {
                        "Complete each check before requesting media spend. Launch listings are free in months 1–6. Record optional paid placements and website packages only when a merchant opts in."
                    }}</p>
                </aside>
            </div>
            <details class="screen-handoff">
                <summary>{move || format!("Merchant coverage in {}", candidate().city)}</summary>
                <p><strong>"Before the local shift. "</strong>"The proposed US-based search and advertising team prepares the merchant roster, fields to verify and contact-test sheet. The editor checks that published hours match the listing and its structured data. "
                    <a href="https://developers.google.com/search/docs/appearance/structured-data/local-business" target="_blank" rel="noopener noreferrer">"Google Search Central guidance"</a></p>
                <p><strong>"Local business hours. "</strong>{move || candidate().source.shift.worksheet(candidate().city)}
                    " "<a href="https://www.nist.gov/pml/time-and-frequency-division/local-time-faqs" target="_blank" rel="noopener noreferrer">"NIST time guidance"</a>" · "
                    <a href="https://www.iana.org/time-zones" target="_blank" rel="noopener noreferrer">"IANA time zones"</a></p>
                <p><strong>"After the local shift. "</strong>"The US acquisition specialist reconciles the call and quote records. The founder in India reviews the results and approves a test cap before the campaign starts."</p>
            </details>
        </section>
    }
}
