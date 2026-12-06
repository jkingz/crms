//! The Forecast: per Owner, the Deals closing in one quarter.

use topcoat::{
    Result,
    context::Cx,
    metadata::Metadata,
    router::{page, query_params},
    view::{View, view},
};

use crate::{
    app::{
        command_palette,
        companies::owner_avatar,
        gate, header, sidebar,
        toolbar::{Choice, filter_menu},
    },
    features::{
        companies::{Filters, format_money, owner_of, owners},
        deals::{Quarter, forecast as forecast_rows},
    },
};

#[query_params(error = bad_request)]
struct ForecastQuery {
    quarter: Option<String>,
}

// No text alignment here: each cell sets its own, since two `text-*` classes don't override by order.
const CELL: &str = "border-border h-[42px] border-b px-3 tabular-nums whitespace-nowrap";
const HEAD: &str =
    "caption-style text-subtle border-border h-[38px] border-b px-3 font-normal whitespace-nowrap";

#[page(with(Metadata::new().title("Forecast · CRMS")))]
async fn forecast(cx: &Cx) -> Result<impl View> {
    let user = gate::signed_in(cx).await?;
    let quarter = Quarter::parse(query_params::<ForecastQuery>(cx)?.quarter.as_deref());
    let owners = owners(user.workspace).await?;
    let (rows, total) = forecast_rows(user.workspace, &owners, quarter).await?;
    let rows: Vec<_> = rows
        .into_iter()
        .map(|r| (owner_of(&owners, &r.owner), r))
        .collect();
    let quarters: Vec<Choice> = Quarter::choices()
        .into_iter()
        .map(|q| (q.label(), q.href(), q == quarter))
        .collect();
    // The other pages' links (profile, palette, Notifications) open on the Companies table.
    let table = Filters::default();
    Ok(view! {
        <main class="flex h-dvh max-w-full overflow-hidden">
            sidebar::sidebar(filters: table.clone(), current: "Forecast", workspace: user.workspace, demo: user.is_demo())
            <section id="forecast" class="flex min-h-0 min-w-0 flex-1 flex-col">
                header::companies_header(
                    profile: table.href_with_profile(&user.name),
                    user: user.clone(),
                    filters: table.clone(),
                    title: "Forecast",
                    tab: 2,
                )
                <div class="flex shrink-0 flex-wrap items-center gap-2 px-4 py-4">
                    filter_menu(id: "quarter", label: "Quarter", choices: quarters)
                </div>
                <div class="border-border min-h-0 flex-1 overflow-auto border-t">
                    <table class="w-full min-w-max text-[14px] leading-none">
                        <thead>
                            <tr>
                                <th scope="col" class=(format!("{HEAD} text-left"))>"Account Owner"</th>
                                <th scope="col" class=(format!("{HEAD} text-right"))>"Open"</th>
                                <th scope="col" class=(format!("{HEAD} text-right"))>"Weighted"</th>
                                <th scope="col" class=(format!("{HEAD} text-right"))>"Won"</th>
                            </tr>
                        </thead>
                        <tbody>
                            for (owner, row) in &rows {
                                <tr class="hover:bg-card/60 transition-colors duration-150 ease-power3-out">
                                    <th scope="row" class=(format!("{CELL} text-left font-normal"))>
                                        <span class="flex items-center gap-1.5">
                                            owner_avatar(owner: owner)
                                            (row.owner.as_str())
                                        </span>
                                    </th>
                                    <td class=(format!("{CELL} text-right"))>(money(row.open))</td>
                                    <td class=(format!("{CELL} text-right"))>(money(row.weighted))</td>
                                    <td class=(format!("{CELL} text-right"))>(money(row.won))</td>
                                </tr>
                            }
                            if rows.is_empty() {
                                <tr>
                                    <td colspan="4" class="caption-style text-muted-foreground h-[120px] text-center">"No Deals close this quarter."</td>
                                </tr>
                            }
                        </tbody>
                        <tfoot>
                            <tr class="bg-card">
                                <th scope="row" class=(format!("{CELL} text-left font-medium"))>"Total"</th>
                                <td class=(format!("{CELL} text-right font-medium"))>(money(total.open))</td>
                                <td class=(format!("{CELL} text-right font-medium"))>(money(total.weighted))</td>
                                <td class=(format!("{CELL} text-right font-medium"))>(money(total.won))</td>
                            </tr>
                        </tfoot>
                    </table>
                </div>
            </section>
        </main>
        command_palette::command_palette(filters: table.clone(), demo: user.is_demo(), workspace: user.workspace)
    })
}

fn money(value: u64) -> String {
    format!("${}", format_money(value))
}
