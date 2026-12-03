use crate::finance::{Assumptions, assumptions, usd};
use leptos::prelude::*;

#[derive(Clone, Copy, PartialEq)]
struct MonthlySale {
    sponsorship: f64,
    package: f64,
    fulfillment: f64,
    gross: f64,
    contribution: f64,
    fixed_direct_costs: f64,
    package_margin: f64,
}

impl MonthlySale {
    fn calculate(data: &Assumptions, sold: [bool; 3], has_package: bool) -> Self {
        let sponsorship = sold
            .into_iter()
            .zip(data.rank_prices)
            .filter_map(|(selected, price)| selected.then_some(price))
            .sum::<f64>();
        let package = if has_package {
            data.website_package_price
        } else {
            0.0
        };
        let pilot = &data.economics;
        let fulfillment = if has_package { pilot.package_cost } else { 0.0 };
        let gross = sponsorship + package;
        let fixed_direct_costs = pilot.ads + pilot.outreach + pilot.direct;
        let contribution = gross - fulfillment - fixed_direct_costs;
        Self {
            sponsorship,
            package,
            fulfillment,
            gross,
            contribution,
            fixed_direct_costs,
            package_margin: data.website_package_price - pilot.package_cost,
        }
    }

    fn break_even_packages(&self) -> Option<u64> {
        let remaining_cents =
            ((self.fixed_direct_costs - self.sponsorship).max(0.0) * 100.0).round() as u64;
        let margin_cents = (self.package_margin.max(0.0) * 100.0).round() as u64;
        if remaining_cents == 0 {
            Some(0)
        } else if margin_cents == 0 {
            None
        } else {
            Some(remaining_cents.div_ceil(margin_cents))
        }
    }
}

fn price(amount: f64) -> String {
    let cents = (amount.abs() * 100.0).round() as u64;
    let dollars = usd((cents / 100) as f64);
    let sign = if amount < 0.0 && cents > 0 { "−" } else { "" };
    if cents % 100 == 0 {
        format!("{sign}{dollars}")
    } else {
        format!("{sign}{dollars}.{:02}", cents % 100)
    }
}

#[component]
pub fn MerchantExample() -> impl IntoView {
    let data = assumptions();
    let ranks = RwSignal::new([true, false, false]);
    let package = RwSignal::new(false);
    let sale = Memo::new(move |_| MonthlySale::calculate(data, ranks.get(), package.get()));

    view! {
        <section class="merchant-example" aria-label="Interactive first-sale illustration">
            <div class="me-content">
                <header class="me-header">
                    <span class="me-kicker">"Revenue illustration"</span>
                    <h2>"What a first sale earns"</h2>
                    <p>"Once Miami’s plumbing category is actively marketed, each position can sell once per calendar month. A plumber can compare attributed calls and quote requests with booked jobs before renewing."</p>
                </header>
                <div class="me-controls">
                    <div class="me-fieldhead">
                        <h3>"Sponsored positions"</h3>
                        <span>{move || format!("{} of 3 sold",ranks.with(|values|values.iter().filter(|&&v|v).count()))}</span>
                    </div>
                    <div class="me-ranks" role="group" aria-label="Select sponsored positions sold">
                        {["First position","Second position","Third position"].into_iter().enumerate().map(|(i,name)| view! {
                            <button class="me-rank" type="button" aria-label=format!("{name}, {} per month",price(data.rank_prices[i]))
                                aria-pressed=move || ranks.with(|values|values[i]).to_string()
                                on:click=move |_| ranks.update(|values|values[i]=!values[i])>
                                <span class="me-rank-name">{name}</span>
                                <strong>{price(data.rank_prices[i])}</strong>
                                <span class="me-rank-state"><span class="me-check" aria-hidden="true"></span>
                                    {move || if ranks.with(|values|values[i]) { "Sold" } else { "Available" }}
                                </span>
                            </button>
                        }).collect_view()}
                    </div>
                    <button type="button" class="me-package" aria-pressed=move || package.get().to_string()
                        aria-label=format!("Include one website and active marketing package, {} per month",price(data.website_package_price))
                        on:click=move |_| package.update(|v|*v=!*v)>
                        <span class="me-toggle" aria-hidden="true"></span><span class="me-package-name">"Website + active marketing"<small>"Optional at any rank or on its own"</small></span>
                        <strong>{price(data.website_package_price)}<small>" / mo"</small></strong>
                    </button>
                </div>
            </div>
            <div class="me-receipt">
                <div class="me-receipt-context">"Miami plumbers · One calendar month"</div>
                <div class="me-total" aria-live="polite" aria-atomic="true">
                    <span>"Monthly gross revenue"</span><strong>{move || sale.with(|s| price(s.gross))}</strong>
                </div>
                <dl class="me-lines">
                    <div><dt>"Sponsored positions"</dt><dd>{move || sale.with(|s|price(s.sponsorship))}</dd></div>
                    <div><dt>"Website + marketing"</dt><dd>{move || sale.with(|s|price(s.package))}</dd></div>
                </dl>
                <details class="me-contribution">
                    <summary><span>"Direct contribution"<i aria-hidden="true"></i></span><strong>{move || sale.with(|s|price(s.contribution))}</strong></summary>
                    <p>"The Miami pilot assumptions deduct these monthly costs from gross revenue."</p>
                    <dl class="me-lines">
                        <div><dt>"Consumer paid media"</dt><dd>{price(data.economics.ads)}</dd></div>
                        <div><dt>"Merchant outreach"</dt><dd>{price(data.economics.outreach)}</dd></div>
                        <div><dt>"Other direct service"</dt><dd>{price(data.economics.direct)}</dd></div>
                        <div><dt>"Package fulfillment"</dt><dd>{move || sale.with(|s|price(s.fulfillment))}</dd></div>
                    </dl>
                    <p>{format!("Each package adds {} in illustrative fulfillment costs. Shared staffing, overhead and taxes come after contribution.",price(data.economics.package_cost))}</p>
                </details>
                <div class="me-break-even">
                    <h3>"What would cover direct costs?"</h3>
                    <strong aria-live="polite">{move || sale.with(|s|match s.break_even_packages() {
                        Some(0) => "0 packages required".to_owned(),
                        Some(1) => "1 total package".to_owned(),
                        Some(n) => format!("{n} total packages"),
                        None => "Packages cannot close the gap".to_owned(),
                    })}</strong>
                    <p>{move || sale.with(|s|match s.break_even_packages() {
                        Some(0) => format!("The selected placements already cover {} in media, outreach and other direct costs.",price(s.fixed_direct_costs)),
                        None => format!("Each package contributes {} after fulfillment. Recheck service cost or sponsorship sales.",price(s.package_margin)),
                        Some(_) => format!("Each {} package leaves {} after {} fulfillment. Sales across merchants could cover the {} left after sponsorship.{}",price(data.website_package_price),price(s.package_margin),price(data.economics.package_cost),price(s.fixed_direct_costs-s.sponsorship),if package.get() {" This total includes the selected package."} else {""}),
                    })}</p>
                    <small>"Break-even illustration at unchanged media, outreach and service costs, before shared overhead and taxes."</small>
                </div>
                <a class="me-link" href="#/economics">"Test the full economics"</a>
            </div>
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_calendar_month_has_three_independent_positions_and_an_optional_service() {
        let data = assumptions();
        let first = MonthlySale::calculate(data, [true, false, false], false);
        assert_eq!(first.gross, 100.0);
        let package_only = MonthlySale::calculate(data, [false; 3], true);
        assert_eq!(package_only.sponsorship, 0.0);
        assert_eq!(package_only.gross, 100.0);
        assert_eq!(package_only.fulfillment, 35.0);
        let all = MonthlySale::calculate(data, [true; 3], true);
        assert_eq!(all.sponsorship, 220.0);
        assert_eq!(all.gross, 320.0);
        assert_eq!(
            all.contribution,
            320.0 - 35.0 - data.economics.ads - data.economics.outreach - data.economics.direct
        );
        assert_eq!(price(-0.4), "−$0.40");
    }

    #[test]
    fn break_even_counts_total_independent_packages_and_handles_unprofitable_service() {
        let mut model = assumptions().clone();
        for (sold, expected) in [([true; 3], 8), ([true, false, false], 10), ([false; 3], 12)] {
            for has_package in [false, true] {
                let sale = MonthlySale::calculate(&model, sold, has_package);
                assert_eq!(sale.break_even_packages(), Some(expected));
            }
        }
        model.economics.package_cost = model.website_package_price;
        assert_eq!(
            MonthlySale::calculate(&model, [true; 3], false).break_even_packages(),
            None
        );
        model.economics.package_cost += 10.0;
        assert_eq!(
            MonthlySale::calculate(&model, [true; 3], false).break_even_packages(),
            None
        );
        model.economics.ads = 0.0;
        model.economics.outreach = 0.0;
        model.economics.direct = 220.0;
        assert_eq!(
            MonthlySale::calculate(&model, [true; 3], true).break_even_packages(),
            Some(0)
        );
        model.economics.direct = 0.0;
        assert_eq!(
            MonthlySale::calculate(&model, [false; 3], false).break_even_packages(),
            Some(0)
        );
        model.economics.direct = 130.0;
        model.economics.package_cost = 35.0;
        assert_eq!(
            MonthlySale::calculate(&model, [false; 3], true).break_even_packages(),
            Some(2)
        );
    }
}
