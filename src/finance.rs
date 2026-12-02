use leptos::prelude::*;
use serde::Deserialize;
use std::collections::HashSet;
use std::sync::OnceLock;

const MONTHS: usize = 12;
const SCENARIOS: [&str; 3] = ["Lean", "Base", "Expansion"];
const PIPELINE: [(&str, &str); 9] = [
    ("uk", "United Kingdom"),
    ("de", "Germany"),
    ("in", "India"),
    ("au", "Australia"),
    ("br", "Brazil"),
    ("ae", "United Arab Emirates · Dubai"),
    ("sg", "Singapore"),
    ("eg", "Egypt"),
    ("sa", "Saudi Arabia"),
];

#[derive(Clone, Deserialize)]
pub struct Line {
    pub id: String,
    pub name: String,
    pub unit: String,
    pub currency: String,
    pub cost: f64,
    pub range_inr: Option<[f64; 2]>,
    pub range_local: Option<[f64; 2]>,
    pub hours_per_unit: Option<f64>,
    pub quantity: [f64; 3],
    pub start: [usize; 3],
    pub duration: [usize; 3],
    pub evidence: String,
    pub result: String,
}

impl Line {
    pub fn monthly_cost_range(&self) -> Option<(&str, [f64; 2])> {
        self.range_local
            .map(|range| (self.currency.as_str(), range))
            .or_else(|| self.range_inr.map(|range| ("INR", range)))
    }
}

#[derive(Clone, Deserialize)]
pub struct Assumptions {
    pub investor_inquiry_recipient: Option<String>,
    pub investment_cap: f64,
    pub free_listing_months: usize,
    pub fx_date: String,
    pub inr_per_usd: f64,
    pub opening_cash: f64,
    pub reserve: [f64; 3],
    pub collections: [f64; MONTHS],
    pub milestones: [String; 3],
    pub lines: Vec<Line>,
    pub rank_prices: [f64; 3],
    pub website_package_price: f64,
    pub economics: Economy,
    economics_presets: Vec<Preset>,
}

static DATA: OnceLock<Assumptions> = OnceLock::new();

fn parse_assumptions(source: &str) -> Result<Assumptions, String> {
    let model: Assumptions = serde_json::from_str(source)
        .map_err(|e| format!("Check data/assumptions.json, line {}. {}", e.line(), e))?;
    model
        .validate()
        .map_err(|message| format!("Check data/assumptions.json. {message}"))?;
    Ok(model)
}

impl Assumptions {
    fn validate(&self) -> Result<(), String> {
        if self.investment_cap < 0.0 {
            return Err("The total investment cap must be nonnegative.".into());
        }
        if !(1..=MONTHS).contains(&self.free_listing_months) {
            return Err("The free listing launch must cover between one and twelve months.".into());
        }
        if self.inr_per_usd <= 0.0 {
            return Err("INR per USD must be greater than zero.".into());
        }
        if self.fx_date.trim().is_empty() || self.milestones.iter().any(|m| m.trim().is_empty()) {
            return Err(
                "Provide a dated exchange-rate assumption and a milestone for each scenario."
                    .into(),
            );
        }
        if self
            .reserve
            .iter()
            .chain(&self.collections)
            .chain(&self.rank_prices)
            .chain([&self.opening_cash, &self.website_package_price])
            .any(|n| *n < 0.0)
        {
            return Err(
                "Opening cash, reserves, collections and offer prices must be nonnegative.".into(),
            );
        }
        if let Some(email) = &self.investor_inquiry_recipient {
            let address = email.split_once('@').is_some_and(|(name, domain)| {
                !name.is_empty() && !domain.is_empty() && !domain.contains('@')
            });
            let plain = email
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b".@_+-".contains(&c));
            if !address || !plain {
                return Err(
                    "Set the investor inquiry recipient to a single email address or null.".into(),
                );
            }
        }
        let mut ids = HashSet::new();
        for line in &self.lines {
            if line.id.is_empty() || !ids.insert(line.id.as_str()) {
                return Err("Each spending line needs a unique ID.".into());
            }
            if !matches!(line.currency.as_str(), "INR" | "USD")
                || line.cost < 0.0
                || line.quantity.iter().any(|q| *q < 0.0)
                || line
                    .start
                    .iter()
                    .chain(&line.duration)
                    .any(|m| !(1..=MONTHS).contains(m))
                || (line.range_inr.is_some() && line.range_local.is_some())
                || line
                    .monthly_cost_range()
                    .is_some_and(|(_, r)| r[0] < 0.0 || r[1] < r[0])
                || line.hours_per_unit.is_some_and(|hours| hours <= 0.0)
            {
                return Err(format!(
                    "Check the costs, currency and month values for {}.",
                    line.id
                ));
            }
        }
        for id in ["us-media", "ca-media", "ca-local"] {
            if !ids.contains(id) {
                return Err(format!("Restore the market spending line with ID {id}."));
            }
        }
        for (code, _) in PIPELINE {
            for kind in ["media", "local", "merchant"] {
                let id = format!("{code}-{kind}");
                if !ids.contains(id.as_str()) {
                    return Err(format!(
                        "Restore the global market spending line with ID {id}."
                    ));
                }
            }
        }
        if self.economics_presets.is_empty() {
            return Err("Include at least one economics scenario.".into());
        }
        if !self.economics.valid() {
            return Err(
                "Check economics costs, counts, conversion rates and paid-search cost per click."
                    .into(),
            );
        }
        for preset in &self.economics_presets {
            if !preset.with_base(&self.economics).valid() {
                return Err(format!(
                    "Check the inputs for the {} economics scenario.",
                    preset.label
                ));
            }
        }
        Ok(())
    }
}

pub async fn load_runtime_assumptions() -> Result<(), String> {
    if DATA.get().is_some() {
        return Ok(());
    }
    #[cfg(target_arch = "wasm32")]
    let model = {
        use wasm_bindgen::JsCast;
        use wasm_bindgen_futures::JsFuture;
        use web_sys::{RequestCache, RequestInit, Response};
        let options = RequestInit::new();
        options.set_cache(RequestCache::NoStore);
        let window = web_sys::window().ok_or("Open the Investment Atlas in a web browser.")?;
        let response: Response = JsFuture::from(window.fetch_with_str_and_init("./data/assumptions.json", &options))
            .await.map_err(|_| "The browser could not load data/assumptions.json. Check the connection and reload.")?
            .dyn_into().map_err(|_| "The server did not return an assumptions file.")?;
        if !response.ok() {
            return Err(format!(
                "The server returned HTTP {} for data/assumptions.json. Check the deployment bundle and reload.",
                response.status()
            ));
        }
        let body = response
            .text()
            .map_err(|_| "The assumptions file could not be read.")?;
        let source = JsFuture::from(body)
            .await
            .ok()
            .and_then(|v| v.as_string())
            .ok_or("The assumptions file could not be read.")?;
        parse_assumptions(&source)?
    };
    #[cfg(not(target_arch = "wasm32"))]
    let model = parse_assumptions(include_str!("../data/assumptions.json"))?;
    let _ = DATA.set(model);
    Ok(())
}

pub fn assumptions() -> &'static Assumptions {
    #[cfg(target_arch = "wasm32")]
    {
        DATA.get()
            .expect("assumptions loaded before mounting the atlas")
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        DATA.get_or_init(|| {
            parse_assumptions(include_str!("../data/assumptions.json"))
                .expect("valid test assumptions")
        })
    }
}

fn grouped(number: u64) -> String {
    let digits = number.to_string();
    let mut result = String::new();
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            result.push(',');
        }
        result.push(ch);
    }
    result
}

pub fn usd(value: f64) -> String {
    let rounded = value.round();
    let sign = if rounded < 0.0 { "−" } else { "" };
    format!("{sign}${}", grouped(rounded.abs() as u64))
}

fn currency_amount(value: f64, currency: &str) -> String {
    if currency == "INR" {
        format!("₹{}", grouped(value.round() as u64))
    } else {
        usd(value)
    }
}

#[derive(Clone)]
struct Allocation {
    qty: f64,
    rate: f64,
    start: usize,
    duration: usize,
}

impl Allocation {
    fn active(&self, month: usize) -> bool {
        month >= self.start && month < self.start + self.duration
    }
}

#[derive(Clone)]
struct Budget {
    lines: Vec<Allocation>,
    excluded_markets: HashSet<&'static str>,
    fx: f64,
    fx_date: String,
    opening: f64,
    reserve: f64,
    receipts: [f64; MONTHS],
}

impl Budget {
    fn new(scenario: usize) -> Self {
        let data = assumptions();
        Self {
            lines: data
                .lines
                .iter()
                .map(|line| Allocation {
                    qty: line.quantity[scenario],
                    rate: line.cost,
                    start: line.start[scenario],
                    duration: line.duration[scenario],
                })
                .collect(),
            excluded_markets: if scenario == 2 {
                PIPELINE.map(|(code, _)| code).into_iter().collect()
            } else {
                HashSet::new()
            },
            fx: data.inr_per_usd,
            fx_date: data.fx_date.clone(),
            opening: data.opening_cash,
            reserve: data.reserve[scenario],
            receipts: data.collections,
        }
    }

    fn monthly_rate(&self, line: usize) -> f64 {
        let row = &self.lines[line];
        let fx = if assumptions().lines[line].currency == "INR" {
            self.fx
        } else {
            1.0
        };
        row.qty * row.rate / fx
    }

    fn line_enabled(&self, i: usize) -> bool {
        !assumptions().lines[i]
            .id
            .split_once('-')
            .is_some_and(|(code, _)| self.excluded_markets.contains(code))
    }

    fn line_total(&self, i: usize) -> f64 {
        let row = &self.lines[i];
        let months = row.duration.min(MONTHS + 1 - row.start);
        self.monthly_rate(i) * months as f64
    }

    fn market_estimate(&self, code: &str) -> String {
        let mut first = MONTHS;
        let mut last = 0;
        let mut cost = 0.0;
        for (i, line) in assumptions().lines.iter().enumerate() {
            if line
                .id
                .split_once('-')
                .is_some_and(|(market, _)| market == code)
            {
                let row = &self.lines[i];
                first = first.min(row.start);
                last = last.max((row.start + row.duration - 1).min(MONTHS));
                cost += self.line_total(i);
            }
        }
        let period = if first == last {
            format!("M{first}")
        } else {
            format!("M{first}–M{last}")
        };
        if code == "in" {
            format!(
                "{period} · {} / {}",
                currency_amount(cost * self.fx, "INR"),
                usd(cost)
            )
        } else {
            format!("{period} · {}", usd(cost))
        }
    }

    fn set_market(&mut self, code: &'static str, include: bool) {
        if include {
            self.excluded_markets.remove(code);
        } else {
            self.excluded_markets.insert(code);
        }
    }

    fn summary(&self, scenario: usize) -> CashSummary {
        let monthly_spend = std::array::from_fn(|m| {
            self.lines
                .iter()
                .enumerate()
                .filter(|(i, row)| row.active(m + 1) && self.line_enabled(*i))
                .map(|(i, _)| self.monthly_rate(i))
                .sum::<f64>()
        });
        let mut cash = self.opening;
        let mut lowest = cash;
        let balances = std::array::from_fn(|m| {
            cash += self.receipts[m] - monthly_spend[m];
            lowest = cash.min(lowest);
            cash
        });
        let runway = balances
            .iter()
            .position(|&balance| balance < -0.000001)
            .unwrap_or(MONTHS);
        CashSummary {
            monthly_spend,
            balances,
            opening: self.opening,
            runway,
            total_spend: monthly_spend.iter().sum(),
            pilot_spend: monthly_spend[..3].iter().sum(),
            funding_gap: (self.reserve - lowest).max(0.0),
            reserve: self.reserve,
            milestone: assumptions().milestones[scenario].clone(),
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct CashSummary {
    pub total_spend: f64,
    pub pilot_spend: f64,
    pub funding_gap: f64,
    pub reserve: f64,
    pub monthly_spend: [f64; MONTHS],
    pub balances: [f64; MONTHS],
    opening: f64,
    pub runway: usize,
    pub milestone: String,
}

impl CashSummary {
    pub fn investment_request(&self) -> f64 {
        self.funding_gap.min(assumptions().investment_cap)
    }

    pub fn unfunded_amount(&self) -> f64 {
        self.funding_gap - self.investment_request()
    }

    fn funded_balance(&self, month: usize) -> f64 {
        self.balances[month] + self.investment_request()
    }

    fn months_above(&self, floor: f64) -> usize {
        let tolerance = 0.000001;
        if self.opening + self.investment_request() + tolerance < floor {
            return 0;
        }
        (0..MONTHS)
            .find(|&month| self.funded_balance(month) + tolerance < floor)
            .unwrap_or(MONTHS)
    }

    pub fn funded_runway(&self) -> usize {
        self.months_above(0.0)
    }

    pub fn reserve_runway(&self) -> usize {
        self.months_above(self.reserve)
    }
}

pub fn base_summary() -> CashSummary {
    Budget::new(1).summary(1)
}

#[derive(Clone)]
struct Book {
    budgets: [Budget; 3],
    active: usize,
}

impl Book {
    fn new() -> Self {
        Self {
            budgets: std::array::from_fn(Budget::new),
            active: 1,
        }
    }
    fn plan(&self) -> &Budget {
        &self.budgets[self.active]
    }
    fn plan_mut(&mut self) -> &mut Budget {
        &mut self.budgets[self.active]
    }
}

#[derive(Clone, Copy)]
struct FinanceState {
    book: RwSignal<Book>,
    economy: RwSignal<Economy>,
    preset: RwSignal<Option<usize>>,
}

impl FinanceState {
    fn new() -> Self {
        Self {
            book: RwSignal::new(Book::new()),
            economy: RwSignal::new(assumptions().economics.clone()),
            preset: RwSignal::new(Some(0)),
        }
    }
}

pub fn provide_finance_state() {
    provide_context(FinanceState::new());
}

fn finance_state() -> FinanceState {
    use_context::<FinanceState>().unwrap_or_else(FinanceState::new)
}

pub fn current_summary() -> CashSummary {
    use_context::<FinanceState>()
        .map(|s| s.book.with(|b| b.plan().summary(b.active)))
        .unwrap_or_else(base_summary)
}

pub fn current_scenario() -> &'static str {
    use_context::<FinanceState>()
        .map(|s| s.book.with(|b| SCENARIOS[b.active]))
        .unwrap_or("Base")
}

fn number_field(
    label: &'static str,
    unit: &'static str,
    min: f64,
    max: f64,
    step: &'static str,
    read: impl Fn() -> f64 + Copy + Send + Sync + 'static,
    write: impl Fn(f64) + Copy + Send + Sync + 'static,
) -> impl IntoView {
    let constrain = move |n: f64| {
        let value = n.clamp(min, max);
        if step == "1" { value.round() } else { value }
    };
    view! {
        <label class="fin-field"><span>{label}</span>
            <span class="fin-input">
                <input type="number" min=min max=max step=step prop:value=move || read().to_string()
                    on:input=move |ev| {
                        if let Ok(n) = event_target_value(&ev).parse::<f64>() {
                            if n.is_finite() && n >= min && n <= max && (step != "1" || n.fract() == 0.0) { write(n); }
                        }
                    }
                    on:change=move |ev| {
                        let input = event_target::<leptos::web_sys::HtmlInputElement>(&ev);
                        let n = input.value_as_number();
                        let clean = if n.is_finite() { constrain(n) } else { read() };
                        input.set_value(&clean.to_string());
                        write(clean);
                    }/>
                <small>{unit}</small>
            </span>
        </label>
    }
}

fn summary_stat(
    label: &'static str,
    value: impl Fn() -> String + Send + Sync + 'static,
) -> impl IntoView {
    view! { <div class="fin-stat"><span>{label}</span><strong>{value}</strong></div> }
}

#[component]
pub fn CapitalPlan() -> impl IntoView {
    let state = finance_state();
    let book = state.book;
    let summary = Memo::new(move |_| book.with(|b| b.plan().summary(b.active)));
    let line_index = RwSignal::new(0usize);
    let picked = move || &assumptions().lines[line_index.get()];
    let amount = move |f: fn(&CashSummary) -> f64| usd(summary.with(f));
    let line_value =
        move |f: fn(&Allocation) -> f64| book.with(|b| f(&b.plan().lines[line_index.get()]));
    let edit_line = move |f: fn(&mut Allocation, f64), n| {
        book.update(|b| f(&mut b.plan_mut().lines[line_index.get_untracked()], n))
    };

    view! {
        <div class="fin-page">
            <header class="fin-header">
                <p class="fin-kicker">"Capital plan · Illustrative"</p>
                <h1>"What the investment buys"</h1>
                <p>"Price a US-based contractor team for search, advertising and merchant outreach. Model the Miami pilot, the first Canadian test and nine optional global markets."</p>
            </header>
            <div class="fin-scenario" aria-label="Capital plan scenario">
                <span class="fin-caption">"Budget scenario"</span>
                <div class="fin-options">{SCENARIOS.into_iter().enumerate().map(|(i, name)| view! {
                    <button type="button" aria-pressed=move || book.with(|b| b.active == i).to_string()
                        on:click=move |_| book.update(|b| b.active = i)>{name}</button>
                }).collect_view()}</div>
            </div>
            <div class="fin-banner">
                <div class="fin-banner-lead"><span>"Modeled investment request"</span><strong>{move || amount(CashSummary::investment_request)}</strong><p>{format!("Founder’s total investment cap is {}.",usd(assumptions().investment_cap))}</p></div>
                <div class="fin-banner-aside"><span>"Planned 12-month milestone"</span><p>{move || summary.with(|s| s.milestone.clone())}</p></div>
            </div>
            <div class="fin-decision" aria-live="polite">
                <strong>{move || summary.with(|s|if s.unfunded_amount()>0.000001 {
                    format!("{} of the cash requirement is unfunded",usd(s.unfunded_amount()))
                } else {"The plan fits within the investment cap".into()})}</strong>
                <p>{move || summary.with(|s|if s.unfunded_amount()>0.000001 {
                    format!("The full plan requires {} including its reserve. Reduce or defer spending, or verify additional collections before committing to the full milestone.",usd(s.funding_gap))
                } else {
                    format!("The modeled investment covers the planned cash requirement, including a {} minimum reserve.",usd(s.reserve))
                })}</p>
            </div>
            <div class="fin-stats">
                {summary_stat("12-month spend", move || amount(|s| s.total_spend))}
                {summary_stat("First 90 days", move || amount(|s| s.pilot_spend))}
                {summary_stat("Minimum reserve", move || amount(|s| s.reserve))}
            </div>
            <section class="fin-panel">
                <div class="fin-panel-heading"><div><h2>"Global market tests"</h2>
                    <p>"The base plan funds work in the US and Canada. The expansion scenario lets you add a bounded test in one city and category at a time."</p></div></div>
                <Show when=move || book.with(|b|b.active == 2)
                    fallback=move || view!{<div class="fin-options"><button type="button" on:click=move |_|book.update(|b|b.active=2)>"Compare expansion tests"</button></div>}>
                    <div class="fin-test-options" role="group" aria-label="Include global market tests">
                        {PIPELINE.into_iter().map(|(code,name)|view!{
                            <label><input type="checkbox" prop:checked=move || book.with(|b|!b.plan().excluded_markets.contains(code))
                                on:change=move |ev|book.update(|b|b.plan_mut().set_market(code,event_target_checked(&ev)))/>
                                <span>{name}<small>{move ||book.with(|b|b.plan().market_estimate(code))}</small></span>
                            </label>
                        }).collect_view()}
                    </div>
                    <p class="fin-foot">"Select a test to include its media, local review and merchant-testing costs. Amounts are illustrative USD equivalents. Edit individual spending lines below. Release each budget only after checking local coverage, merchant interest and tracking."</p>
                </Show>
            </section>
            <section class="fin-panel">
                <div class="fin-panel-heading"><div><h2>"Monthly spend"</h2><p>"Gold marks the 90-day pilot. Each month includes the planned outflow in USD and one contingency allowance."</p></div><span class="fin-tag">"12 months"</span></div>
                <figure class="fin-chart"><div class="fin-columns" aria-hidden="true">
                    {(0..MONTHS).map(|m| view! {
                        <div class="fin-column" title=move || format!("Month {} · {}",m+1,summary.with(|s| usd(s.monthly_spend[m])))>
                            <div class="fin-column-track"><i style:height=move || summary.with(|s| {
                                let peak = s.monthly_spend.iter().copied().fold(0.0, f64::max);
                                format!("{}%",if peak > 0.0 { 100.0*s.monthly_spend[m]/peak } else { 0.0 })
                            })></i></div><span>{format!("M{}",m+1)}</span>
                        </div>
                    }).collect_view()}
                </div><figcaption>{move || summary.with(|s| format!(
                    "Opening cash and collections cover {} full months. With the modeled investment, cash lasts {} full months and the reserve is maintained for {} full months within this plan.", s.runway,s.funded_runway(),s.reserve_runway()))}</figcaption></figure>
                <details class="fin-details"><summary>"Monthly cash ledger and expected collections"</summary>
                    <p>"Enter collections in the month cash is received. Before funding, closing cash equals opening cash plus receipts less spend. After funding adds the capped investment at the start of the plan. A negative balance marks spending the available cash cannot cover."</p>
                    <div class="fin-table-wrap" tabindex="0" role="region" aria-label="Monthly cash ledger">
                        <table><thead><tr><th>"Month"</th><th>"Spend"</th><th>"Collections (USD)"</th><th>"Before funding"</th><th>"After funding"</th></tr></thead><tbody>
                            {(0..MONTHS).map(|m| view! { <tr><th scope="row">{format!("M{}",m+1)}</th>
                                <td>{move || summary.with(|s| usd(s.monthly_spend[m]))}</td>
                                <td><label class="fin-receipt"><span class="fin-sr">{format!("Expected collections in month {}, USD",m+1)}</span>
                                    <input type="number" min="0" step="0.01" prop:value=move || book.with(|b| b.plan().receipts[m].to_string())
                                        on:input=move |ev| { if let Ok(n) = event_target_value(&ev).parse::<f64>() { if n.is_finite() && n >= 0.0 { book.update(|b| b.plan_mut().receipts[m] = n); } } }
                                        on:change=move |ev| { let el=event_target::<leptos::web_sys::HtmlInputElement>(&ev); let n=el.value_as_number(); let n=if n.is_finite() {n.max(0.0)} else {0.0}; el.set_value(&n.to_string()); book.update(|b| b.plan_mut().receipts[m]=n); }/></label></td>
                                <td>{move || summary.with(|s| usd(s.balances[m]))}</td><td>{move || summary.with(|s| usd(s.funded_balance(m)))}</td>
                            </tr> }).collect_view()}
                        </tbody></table>
                    </div>
                </details>
            </section>
            <section class="fin-panel">
                <div class="fin-panel-heading"><div><h2>"Cash assumptions"</h2><p>"US contractor budgets are in USD. The dated INR exchange rate converts costs for the optional India market test. Replace it with a documented rate before fundraising."</p></div></div>
                <div class="fin-fields">
                    {number_field("Opening cash","USD",0.0,1e9,"0.01",move || book.with(|b| b.plan().opening), move |n| book.update(|b| b.plan_mut().opening = n))}
                    {number_field("Minimum cash reserve","USD",0.0,1e9,"0.01",move || book.with(|b| b.plan().reserve), move |n| book.update(|b| b.plan_mut().reserve = n))}
                    {number_field("Exchange rate","INR / USD",0.01,1e5,"0.01",move || book.with(|b| b.plan().fx), move |n| book.update(|b| b.plan_mut().fx = n))}
                    <label class="fin-field"><span>"Rate assumption date"</span><span class="fin-input"><input type="date" prop:value=move || book.with(|b| b.plan().fx_date.clone())
                        on:change=move |ev| {let date = event_target_value(&ev); if !date.is_empty() {book.update(|b| b.plan_mut().fx_date = date);}}/></span></label>
                </div>
            </section>
            <section class="fin-panel">
                <div class="fin-panel-heading"><div><h2>"Edit a spending line"</h2><p>"Choose a line to change its monthly commitment or timing. Each scenario keeps its own edits for this visit."</p></div></div>
                <label class="fin-field fin-select"><span>"Spending line"</span><select aria-label="Spending line" prop:value=move || line_index.get().to_string()
                    on:change=move |ev| { if let Ok(i) = event_target_value(&ev).parse::<usize>() { if i < assumptions().lines.len() { line_index.set(i); } } }>
                    {assumptions().lines.iter().enumerate().map(|(i,line)| view!{<option value=i.to_string()>{line.name.clone()}</option>}).collect_view()}
                </select></label>
                <div class="fin-fields">
                    {number_field("Monthly quantity","units",0.0,1000.0,"0.1",move || line_value(|a| a.qty), move |n| edit_line(|a,n| a.qty=n,n))}
                    <div class="fin-rate-field">{number_field("Monthly unit price","",0.0,1e8,"0.01",move || line_value(|a| a.rate), move |n| edit_line(|a,n| a.rate=n,n))}<small>{move || picked().currency.clone()}</small></div>
                    {number_field("Start month","month",1.0,12.0,"1",move || line_value(|a| a.start as f64), move |n| edit_line(|a,n| a.start=n as usize,n))}
                    {number_field("Duration","months",1.0,12.0,"1",move || line_value(|a| a.duration as f64), move |n| edit_line(|a,n| a.duration=n as usize,n))}
                </div>
                <dl class="fin-line-note">
                    <div><dt>"Cost basis"</dt><dd>{move || format!("{} per {} · {}",currency_amount(line_value(|a|a.rate),&picked().currency),picked().unit,picked().evidence)}</dd></div>
                    {move || picked().monthly_cost_range().map(|(currency,range)|view!{
                        <div><dt>"Planning range"</dt><dd>{format!("{}–{} per {}",currency_amount(range[0],currency),currency_amount(range[1],currency),picked().unit)}{picked().hours_per_unit.map(|hours|format!(" · about {hours} hours"))}</dd></div>
                    })}
                    <div><dt>"Intended result"</dt><dd>{move || picked().result.clone()}</dd></div>
                    <div><dt>"In-plan total"</dt><dd>{move || book.with(|b|{
                        let i=line_index.get(); let p=b.plan();
                        if p.line_enabled(i) {usd(p.line_total(i))} else {format!("{} if you select its global market test. Currently $0.",usd(p.line_total(i)))}
                    })}</dd></div>
                </dl>
                <details class="fin-details"><summary>"View all spending lines"</summary><div class="fin-table-wrap" tabindex="0" role="region" aria-label="Spending line allocations"><table>
                    <thead><tr><th>"Spending line"</th><th>"Qty"</th><th>"Unit / month"</th><th>"Starts"</th><th>"Duration"</th><th>"In-plan cost (USD)"</th></tr></thead>
                    <tbody>{assumptions().lines.iter().enumerate().map(|(i,line)| view! { <tr><th scope="row">{line.name.clone()}</th>
                        <td>{move || book.with(|b| b.plan().lines[i].qty.to_string())}</td>
                        <td>{move || book.with(|b| currency_amount(b.plan().lines[i].rate,&line.currency))}</td>
                        <td>{move || book.with(|b| format!("M{}",b.plan().lines[i].start))}</td><td>{move || book.with(|b| format!("{} mo",b.plan().lines[i].duration))}</td>
                        <td>{move || book.with(|b| { let p = b.plan(); usd(if p.line_enabled(i) {p.line_total(i)} else {0.0}) })}</td>
                    </tr> }).collect_view()}</tbody>
                </table></div></details>
            </section>
        </div>
    }
}

#[derive(Clone, Deserialize, PartialEq)]
pub struct Economy {
    pub cities: f64,
    pub categories: f64,
    pub fill: [f64; 3],
    pub packages: f64,
    pub package_cost: f64,
    pub premium: f64,
    pub ads: f64,
    pub staff: f64,
    pub direct: f64,
    pub shared: f64,
    pub outreach: f64,
    pub cpc: f64,
    pub conversion: f64,
    pub sponsor_share: f64,
    pub close_rate: f64,
    pub job_profit: f64,
    pub contacted: f64,
    pub new_merchants: f64,
}

#[derive(Clone, Deserialize)]
struct Preset {
    label: String,
    description: String,
    cities: Option<f64>,
    categories: Option<f64>,
    fill: Option<f64>,
    direct: Option<f64>,
    cpc: Option<f64>,
    conversion: Option<f64>,
}

impl Preset {
    fn model(&self) -> Economy {
        self.with_base(&assumptions().economics)
    }

    fn with_base(&self, base: &Economy) -> Economy {
        let mut model = base.clone();
        if let (Some(cities), Some(categories), Some(fill), Some(direct)) =
            (self.cities, self.categories, self.fill, self.direct)
        {
            model.cities = cities;
            model.categories = categories;
            model.fill = [fill; 3];
            model.direct = direct;
            model.ads = 0.0;
            model.outreach = 0.0;
            model.staff = 0.0;
            model.shared = 0.0;
            model.packages = 0.0;
            model.premium = 0.0;
            model.contacted = 0.0;
            model.new_merchants = 0.0;
        }
        if let Some(cpc) = self.cpc {
            model.cpc = cpc;
        }
        if let Some(conversion) = self.conversion {
            model.conversion = conversion;
        }
        model
    }
}

#[derive(Clone, PartialEq, Debug)]
struct EconomicsResult {
    sponsored: f64,
    packages: f64,
    fulfillment: f64,
    gross: f64,
    direct_costs: f64,
    contribution: f64,
    net: f64,
    burn: f64,
    sold: f64,
    clicks: f64,
    inquiries: f64,
    per_merchant: Option<f64>,
}

impl Economy {
    fn cohort_valid(&self) -> bool {
        self.new_merchants <= self.contacted
    }

    fn valid(&self) -> bool {
        let counts = [
            self.cities,
            self.categories,
            self.packages,
            self.contacted,
            self.new_merchants,
        ];
        let costs = [
            self.premium,
            self.package_cost,
            self.ads,
            self.staff,
            self.direct,
            self.shared,
            self.outreach,
            self.job_profit,
        ];
        self.cpc > 0.0
            && self.cities >= 1.0
            && self.categories >= 1.0
            && self.cohort_valid()
            && counts.iter().all(|v| *v >= 0.0 && v.fract() == 0.0)
            && costs.iter().all(|v| *v >= 0.0)
            && self
                .fill
                .iter()
                .chain([&self.conversion, &self.sponsor_share, &self.close_rate])
                .all(|v| (0.0..=100.0).contains(v))
    }

    fn evaluate(&self) -> EconomicsResult {
        let inventory = self.cities * self.categories;
        let sold = inventory * self.fill.iter().sum::<f64>() / 100.0;
        let prices = assumptions().rank_prices;
        let sponsored = self
            .fill
            .iter()
            .zip(prices)
            .map(|(fill, price)| inventory * fill / 100.0 * price * (1.0 + self.premium / 100.0))
            .sum::<f64>();
        let packages = self.packages * assumptions().website_package_price;
        let fulfillment = self.packages * self.package_cost;
        let gross = sponsored + packages;
        let direct_costs = self.ads + self.outreach + self.direct + fulfillment;
        let contribution = gross - direct_costs;
        let net = contribution - self.staff - self.shared;
        let clicks = self.ads / self.cpc;
        let inquiries = clicks * self.conversion / 100.0;
        let per_merchant = (sold > 0.0).then(|| inquiries * self.sponsor_share / 100.0 / sold);
        EconomicsResult {
            sponsored,
            packages,
            fulfillment,
            gross,
            direct_costs,
            contribution,
            net,
            burn: (-net).max(0.0),
            sold,
            clicks,
            inquiries,
            per_merchant,
        }
    }
}

fn econ_field(
    state: FinanceState,
    label: &'static str,
    unit: &'static str,
    min: f64,
    max: f64,
    step: &'static str,
    read: fn(&Economy) -> f64,
    write: fn(&mut Economy, f64),
) -> impl IntoView {
    number_field(
        label,
        unit,
        min,
        max,
        step,
        move || state.economy.with(read),
        move |n| {
            state.economy.update(|e| write(e, n));
            state.preset.set(None);
        },
    )
}

fn exact_usd(value: f64) -> String {
    let dollars = (value.abs() * 100.0).round() as u64;
    let sign = if value < 0.0 { "−" } else { "" };
    format!("{sign}${}.{:02}", grouped(dollars / 100), dollars % 100)
}

fn ratio_money(num: f64, denom: f64) -> String {
    if denom > 0.0 {
        exact_usd(num / denom)
    } else {
        "—".into()
    }
}

#[component]
pub fn Economics() -> impl IntoView {
    let state = finance_state();
    let economy = state.economy;
    let presets = &assumptions().economics_presets;
    let result = Memo::new(move |_| economy.with(Economy::evaluate));
    let money = move |f: fn(&EconomicsResult) -> f64| {
        let value = result.with(f);
        let cents = (value.abs() * 100.0).round() as u64;
        if cents % 100 == 0 {
            usd(value)
        } else {
            exact_usd(value)
        }
    };
    view! {
        <div class="fin-page">
            <header class="fin-header"><p class="fin-kicker">"Unit economics · Illustrative"</p>
                <h1>"Test the economics"</h1>
                <p>"Change inventory, demand and operating costs to see what a local category earns and what each advertiser receives."</p>
            </header>
            <div class="fin-scenario"><span class="fin-caption">"Load a scenario"</span><div class="fin-options" aria-label="Economics scenario">
                {presets.iter().enumerate().map(|(i,p)| view! { <button type="button"
                    aria-pressed=move || (state.preset.get() == Some(i)).to_string()
                    on:click=move |_| { economy.set(p.model()); state.preset.set(Some(i)); }>{p.label.clone()}</button>
                }).collect_view()}
            </div></div>
            <p class="fin-preset-note">{move || state.preset.get().map(|i| presets[i].description.as_str()).unwrap_or("Custom scenario using your selected assumptions.")}</p>
            <div class="fin-stats fin-econ-stats">
                {summary_stat("Monthly gross revenue",move || money(|r|r.gross))}
                {summary_stat("Direct contribution",move || money(|r|r.contribution))}
                {summary_stat("Operating cash burn",move || money(|r|r.burn))}
            </div>
            <section class="fin-panel"><div class="fin-panel-heading"><div><h2>"Inventory and sell-through"</h2>
                <p>"Each city-category has three monthly sponsored positions. Expected sales can be fractional across categories or months."</p></div></div>
                <div class="fin-fields">
                    {econ_field(state,"Cities","cities",1.0,10000.0,"1",|e| e.cities, |e,n|e.cities=n)}
                    {econ_field(state,"Active categories per city","categories",1.0,10000.0,"1",|e| e.categories, |e,n|e.categories=n)}
                    {econ_field(state,"Website & marketing packages","subscribers",0.0,1e8,"1",|e|e.packages,|e,n|e.packages=n)}
                    {econ_field(state,"Auction premium","%",0.0,1000.0,"0.1",|e|e.premium,|e,n|e.premium=n)}
                </div>
                <div class="fin-ranks">{["First position","Second position","Third position"].into_iter().enumerate().map(|(i,name)| view!{
                    <label class="fin-rank"><span>{name}<small>{format!("{} / month",usd(assumptions().rank_prices[i]))}</small></span>
                        <input type="range" min="0" max="100" step="1" aria-label=format!("{name} sell-through")
                            prop:value=move || economy.with(|e|e.fill[i].to_string())
                            on:input=move |ev| { if let Ok(n) = event_target_value(&ev).parse::<f64>() { economy.update(|e| e.fill[i] = n.clamp(0.0,100.0)); state.preset.set(None); } }/>
                        <strong>{move || economy.with(|e| format!("{}%",e.fill[i]))}</strong>
                    </label>
                }).collect_view()}</div>
                <div class="fin-reads"><div><span>"Basic listing revenue"</span><strong>"$0"</strong></div>
                    <div><span>"Monthly sponsorships"</span><strong>{move || money(|r|r.sponsored)}</strong></div>
                    <div><span>{format!("Website + marketing at {}",usd(assumptions().website_package_price))}</span><strong>{move || money(|r|r.packages)}</strong></div>
                    <div><span>"Annualized gross scenario"</span><strong>{move || money(|r|r.gross*12.0)}</strong></div>
                </div>
                <p class="fin-foot">{format!("Basic listings are free in launch months 1–{} to build coverage and attract customer inquiries. The model assigns no subsequent basic listing price or automatic paid conversion.",assumptions().free_listing_months)}</p>
                <p class="fin-foot">"From month 1, merchants may buy a sponsored position in an actively marketed city-category or choose the separate website and active marketing package at any rank. Only confirmed receipts belong in the cash plan."</p>
            </section>
            <section class="fin-panel"><div class="fin-panel-heading"><div><h2>"Monthly operating costs"</h2><p>"Enter portfolio costs in USD and fulfillment per package. Contribution deducts media, outreach, package fulfillment and other direct service. Burn also accounts for shared staff and overhead."</p></div></div>
                <div class="fin-fields">
                    {econ_field(state,"Consumer paid media","USD",0.0,1e9,"0.01",|e|e.ads,|e,n|e.ads=n)}
                    {econ_field(state,"Merchant outreach","USD",0.0,1e9,"0.01",|e|e.outreach,|e,n|e.outreach=n)}
                    {econ_field(state,"Other direct costs","USD",0.0,1e9,"0.01",|e|e.direct,|e,n|e.direct=n)}
                    {econ_field(state,"Fulfillment per website package","USD",0.0,1e7,"0.01",|e|e.package_cost,|e,n|e.package_cost=n)}
                    {econ_field(state,"Shared staffing","USD",0.0,1e9,"0.01",|e|e.staff,|e,n|e.staff=n)}
                    {econ_field(state,"Other shared overhead","USD",0.0,1e9,"0.01",|e|e.shared,|e,n|e.shared=n)}
                </div>
                <div class="fin-reads"><div><span>"Total direct costs"</span><strong>{move || money(|r|r.direct_costs)}</strong></div>
                    <div><span>"Package fulfillment included"</span><strong>{move || money(|r|r.fulfillment)}</strong></div>
                    <div><span>"Net operating cash flow"</span><strong>{move || money(|r|r.net)}</strong></div></div>
                <p class="fin-foot">"Monthly operating cash flow assumes same-month collection. The capital plan models actual receipt timing. Both calculations exclude taxes and financing costs."</p>
            </section>
            <section class="fin-panel"><div class="fin-panel-heading"><div><h2>"Homeowner acquisition"</h2>
                <p>"Paid search buys visits. A qualified inquiry is a de-duplicated call or quote request from a homeowner in the service area."</p></div></div>
                <div class="fin-fields">
                    {econ_field(state,"Paid search cost per click","USD",0.01,1e5,"0.01",|e|e.cpc,|e,n|e.cpc=n)}
                    {econ_field(state,"Visitors who make a qualified inquiry","%",0.0,100.0,"0.1",|e|e.conversion,|e,n|e.conversion=n)}
                    {econ_field(state,"Qualified inquiries reaching sponsors","%",0.0,100.0,"0.1",|e|e.sponsor_share,|e,n|e.sponsor_share=n)}
                </div>
                <div class="fin-reads"><div><span>"Paid visits"</span><strong>{move || result.with(|r|format!("{:.1}",r.clicks))}</strong></div>
                    <div><span>"Qualified inquiries"</span><strong>{move || result.with(|r|format!("{:.1}",r.inquiries))}</strong></div>
                    <div><span>"Cost per qualified inquiry"</span><strong>{move || ratio_money(economy.with(|e|e.ads),result.with(|r|r.inquiries))}</strong></div></div>
            </section>
            <section class="fin-panel"><div class="fin-panel-heading"><div><h2>"Merchant acquisition and renewal"</h2>
                <p>"Outreach and opt-in auction emails recruit plumbers. Compare new paying merchants with unique eligible merchants contacted in the same cohort."</p></div></div>
                <div class="fin-fields">
                    {econ_field(state,"Eligible merchants contacted","merchants",0.0,1e7,"1",|e|e.contacted,|e,n|e.contacted=n)}
                    {econ_field(state,"New paying merchants","merchants",0.0,1e7,"1",|e|e.new_merchants,|e,n|e.new_merchants=n)}
                    {econ_field(state,"Inquiries that book a job","%",0.0,100.0,"0.1",|e|e.close_rate,|e,n|e.close_rate=n)}
                    {econ_field(state,"Gross profit per booked job","USD",0.0,1e7,"0.01",|e|e.job_profit,|e,n|e.job_profit=n)}
                </div>
                <div role="status">{move || (!economy.with(Economy::cohort_valid)).then(||view!{
                    <p class="fin-foot"><strong>"Check the merchant cohort. "</strong>"New paying merchants must be at most the number contacted. Correct either count to calculate acquisition cost and conversion."</p>
                })}</div>
                <div class="fin-reads"><div><span>"Outreach cost per new payer"</span><strong>{move || economy.with(|e|if e.cohort_valid() {ratio_money(e.outreach,e.new_merchants)} else {"—".into()})}</strong></div>
                    <div><span>"Contact-to-payer rate"</span><strong>{move || economy.with(|e|if e.cohort_valid() && e.contacted > 0.0 {format!("{:.1}%",100.0*e.new_merchants/e.contacted)} else {"—".into()})}</strong></div>
                    <div><span>"Paid inquiries per advertiser"</span><strong>{move || result.with(|r|r.per_merchant.map(|n|format!("{n:.1}")).unwrap_or_else(||"—".into()))}</strong></div></div>
                <p class="fin-foot">"The model assigns the sponsored share of inquiries evenly to filled positions, with one advertiser per position. Validate that split against attributed calls and quotes."</p>
                <div class="fin-table-wrap" tabindex="0" role="region" aria-label="Advertiser renewal economics"><table>
                    <thead><tr><th>"Sponsored position"</th><th>"Monthly fee"</th><th>"Inquiries needed to cover fee"</th><th>"Expected job profit less fee"</th></tr></thead>
                    <tbody>{["First","Second","Third"].into_iter().enumerate().map(|(i,name)|{
                        let price = move || economy.with(|e| assumptions().rank_prices[i]*(1.0+e.premium/100.0));
                        view! {<tr><th scope="row">{name}</th><td>{move || exact_usd(price())}</td>
                            <td>{move || economy.with(|e| {let value=e.job_profit*e.close_rate/100.0; if value>0.0 {format!("{:.1}",(price()/value*10.0).ceil()/10.0)} else {"No break-even at this rate".into()}})}</td>
                            <td>{move || { let share=economy.with(|e| e.fill[i]); if share==0.0 {"No advertiser".into()} else {result.with(|r|r.per_merchant.map(|n|economy.with(|e| exact_usd(n*e.close_rate/100.0*e.job_profit-price()))).unwrap_or_else(||"—".into()))} }}</td>
                        </tr>}
                    }).collect_view()}</tbody></table></div>
                <p class="fin-foot">"Renewal becomes economically plausible when attributed job profit covers the fee. Compare paid renewals only among opt-in advertisers whose placements came up for renewal. Verify job outcomes and margins with those merchants."</p>
            </section>
            <aside class="fin-decision"><strong>{move || result.with(|r|if r.contribution < 0.0 {"Pause additional paid media"} else {"Review merchant evidence before expanding"})}</strong>
                <p>{move || result.with(|r|if r.contribution < 0.0 {"At this mix, direct costs exceed category revenue. Cap the campaign, check lead quality and attribution, then test organic landing pages and a narrower keyword set."} else {"Positive direct contribution clears one proposed gate. Check verified supply, repeatable qualified demand and merchant feedback. Review renewals when opt-in paid placements become eligible."})}</p>
            </aside>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_unusable_deployed_assumptions() {
        let mut source: serde_json::Value =
            serde_json::from_str(include_str!("../data/assumptions.json")).unwrap();
        source["inr_per_usd"] = 0.into();
        assert!(
            parse_assumptions(&source.to_string())
                .err()
                .unwrap()
                .contains("INR per USD")
        );
        source["inr_per_usd"] = 90.into();
        source["economics"]["new_merchants"] = 99.into();
        assert!(parse_assumptions(&source.to_string()).is_err());
        source["economics"]["new_merchants"] = 2.into();
        source["website_package_price"] = 130.into();
        source["investor_inquiry_recipient"] = "investor@example.org".into();
        let parsed = parse_assumptions(&source.to_string()).unwrap();
        near(parsed.website_package_price, 130.0);
        assert_eq!(
            parsed.investor_inquiry_recipient.as_deref(),
            Some("investor@example.org")
        );
        assert!(parse_assumptions("{").is_err());
    }
    fn near(actual: f64, expected: f64) {
        assert!(
            (actual - expected).abs() < 0.000001,
            "{actual} vs {expected}"
        );
    }

    #[test]
    fn illustrative_inventory_cases() {
        let presets = &assumptions().economics_presets;
        let full = presets[1].model().evaluate();
        near(full.sponsored, 220.0);
        near(full.contribution, 90.0);
        let half = presets[2].model().evaluate();
        near(half.sponsored, 110.0);
        near(half.contribution, -20.0);
        let scale = presets[3].model().evaluate();
        near(scale.sponsored, 88000.0);
        near(scale.gross * 12.0, 1056000.0);
    }

    #[test]
    fn optional_global_tests_only_change_the_selected_expansion_budget() {
        let base = Budget::new(1);
        let before = base.summary(1);
        near(before.total_spend, 95000.0);
        near(before.funding_gap, 100000.0);
        near(before.pilot_spend, 24475.0);
        near(before.investment_request(), 100000.0);
        near(before.unfunded_amount(), 0.0);
        assert_eq!(before.funded_runway(), 12);
        assert_eq!(before.reserve_runway(), 12);
        near(before.funded_balance(11), 5000.0);
        let lean = Budget::new(0).summary(0);
        near(lean.investment_request(), 54875.0);
        near(lean.unfunded_amount(), 0.0);
        let mut expansion = Budget::new(2);
        let original = expansion.summary(2);
        near(original.funding_gap, 159250.0);
        near(original.investment_request(), 100000.0);
        near(original.unfunded_amount(), 59250.0);
        assert_eq!(original.funded_runway(), 8);
        assert_eq!(original.reserve_runway(), 7);
        let costs = [
            650.0, 800.0, 400.0, 650.0, 650.0, 850.0, 750.0, 525.0, 800.0,
        ];
        for ((code, _), cost) in PIPELINE.into_iter().zip(costs) {
            expansion.set_market(code, true);
            near(
                expansion.summary(2).funding_gap - original.funding_gap,
                cost,
            );
            expansion.set_market(code, false);
            near(expansion.summary(2).funding_gap, original.funding_gap);
        }
        expansion.set_market("in", true);
        assert!(expansion.market_estimate("in").contains("₹34,000 / $400"));
        expansion.fx *= 2.0;
        let revised = expansion.summary(2);
        expansion.set_market("in", false);
        near(
            revised.total_spend - expansion.summary(2).total_spend,
            200.0,
        );
        near(base.summary(1).funding_gap, before.funding_gap);
    }

    #[test]
    fn funding_covers_worst_month_even_after_late_collections() {
        let mut budget = Budget::new(1);
        for line in &mut budget.lines {
            line.qty = 0.0;
        }
        let i = assumptions()
            .lines
            .iter()
            .position(|line| line.id == "tools")
            .unwrap();
        budget.lines[i] = Allocation {
            qty: 1.0,
            rate: 100.0,
            start: 1,
            duration: 6,
        };
        budget.opening = 200.0;
        budget.reserve = 150.0;
        budget.receipts = [0.0; 12];
        budget.receipts[5] = 1000.0;
        let summary = budget.summary(1);
        near(summary.total_spend, 600.0);
        near(summary.funding_gap, 450.0);
        assert_eq!(summary.runway, 2);
        assert!(summary.balances[11] > 0.0);
        near(summary.investment_request(), 450.0);
        assert_eq!(summary.reserve_runway(), 12);

        budget.lines[i].rate = 60000.0;
        budget.lines[i].duration = 2;
        budget.opening = 0.0;
        budget.reserve = 5000.0;
        budget.receipts = [0.0; MONTHS];
        budget.receipts[2] = 100000.0;
        let over_cap = budget.summary(1);
        near(over_cap.funding_gap, 125000.0);
        near(over_cap.investment_request(), 100000.0);
        near(over_cap.unfunded_amount(), 25000.0);
        near(over_cap.funded_balance(1), -20000.0);
        near(over_cap.funded_balance(11), 80000.0);
        assert_eq!(over_cap.funded_runway(), 1);
        assert_eq!(over_cap.reserve_runway(), 1);

        budget.lines[i].rate = 48000.0;
        budget.reserve = 10000.0;
        let reserve_gap = budget.summary(1);
        near(reserve_gap.unfunded_amount(), 6000.0);
        assert_eq!(reserve_gap.funded_runway(), 12);
        assert_eq!(reserve_gap.reserve_runway(), 1);
    }

    #[test]
    fn inquiry_model_handles_empty_inventory_and_zero_conversion() {
        let mut e = assumptions().economics.clone();
        near(e.evaluate().inquiries, 12.0);
        near(e.evaluate().per_merchant.unwrap(), 3.0);
        e.fill = [0.0; 3];
        e.conversion = 0.0;
        let result = e.evaluate();
        near(result.inquiries, 0.0);
        near(result.gross, 0.0);
        assert!(result.per_merchant.is_none());
        e.packages = 2.0;
        e.package_cost = 35.0;
        let with_packages = e.evaluate();
        near(with_packages.packages, 200.0);
        near(with_packages.fulfillment, 70.0);
        near(with_packages.contribution - result.contribution, 130.0);
    }

    #[test]
    fn usd_hire_date_affects_base_gap_and_fx_only_affects_inr_costs() {
        let mut budget = Budget::new(1);
        let base = budget.summary(1);
        let cost = budget.monthly_rate(0);
        budget.lines[0].start += 1;
        near(base.funding_gap - budget.summary(1).funding_gap, cost);
        budget.fx *= 2.0;
        near(budget.summary(1).funding_gap, base.funding_gap - cost);
        budget.opening = base.funding_gap * 2.0;
        near(budget.summary(1).funding_gap, 0.0);
    }

    #[test]
    fn hiring_ranges_keep_their_declared_currency() {
        let mut source: serde_json::Value =
            serde_json::from_str(include_str!("../data/assumptions.json")).unwrap();
        let model = parse_assumptions(&source.to_string()).unwrap();
        assert_eq!(
            model.lines[0].monthly_cost_range(),
            Some(("USD", [1800.0, 3000.0]))
        );
        assert_eq!(model.lines[0].hours_per_unit, Some(32.0));
        let row = &mut source["lines"][0];
        row.as_object_mut().unwrap().remove("range_local");
        row["range_inr"] = serde_json::json!([70000.0, 110000.0]);
        let legacy = parse_assumptions(&source.to_string()).unwrap();
        assert_eq!(
            legacy.lines[0].monthly_cost_range(),
            Some(("INR", [70000.0, 110000.0]))
        );
        source["lines"][0]["range_inr"] = serde_json::json!([110000.0, 70000.0]);
        assert!(parse_assumptions(&source.to_string()).is_err());
    }
}
