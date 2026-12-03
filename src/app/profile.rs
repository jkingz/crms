//! The Owner profile sheet, laid out like crmx's `components/companies/profile`.

use topcoat::{
    Result,
    context::Cx,
    icon::icon,
    runtime::{link_attrs, prefetch_mode},
    view::{View, attributes, component, view},
};

use crate::{
    app::{
        button,
        companies::{company_logo, segment_bar},
        detail::section,
        sheet::{FOOTER, sheet},
    },
    features::companies::{
        CURRENT_USER, Company, Filters, Owner, format_money, owner_contact, owner_role,
        profile_accounts, profile_totals,
    },
    icons,
};

#[component]
pub async fn owner_profile(
    cx: &Cx,
    person: Option<&'static Owner>,
    filters: Filters,
) -> Result<impl View> {
    let close = filters.href();
    let me = person.is_some_and(|p| p.name == CURRENT_USER.name);
    let accounts = person.map(|p| profile_accounts(p.name)).unwrap_or_default();
    // "Filter table by owner" shows this Owner's rows; the Current User's button shows all.
    let show = Filters {
        owner: person.filter(|_| !me).map(|p| p.name),
        ..filters
    }
    .href();
    let action = if me {
        "Show all accounts"
    } else {
        "Filter table by owner"
    };
    Ok(view! {
        sheet(
            id: "owner-profile",
            open: person.is_some(),
            title: if me { "My Profile" } else { "Owner Profile" },
            glyph: icons::USERS,
            close: close.clone(),
            close_label: "Close profile",
            width: "sm:w-[480px]",
            if let Some(person) = person {
                <div class="min-h-0 flex-1 overflow-y-auto">
                    profile_body(person: person, me: me, accounts: accounts.clone(), filters: filters)
                </div>
            } else {
                <div class="flex-1"></div>
            }
            <div class=(FOOTER)>
                <a (link_attrs(cx, close, prefetch_mode(cx))) class=(button::subtle_sm())>"Close"</a>
                if accounts.is_empty() {
                    <button type="button" disabled=(true) class=(format!("{} disabled:pointer-events-none disabled:opacity-50", button::primary_sm()))>(action)</button>
                } else {
                    <a (link_attrs(cx, show, prefetch_mode(cx))) class=(button::primary_sm())>(action)</a>
                }
            </div>
        )
    })
}

#[component]
async fn profile_body(
    cx: &Cx,
    person: &'static Owner,
    me: bool,
    accounts: Vec<&'static Company>,
    filters: Filters,
) -> Result<impl View> {
    let (email, phone) = owner_contact(person.name);
    let tel: String = phone
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == '+')
        .collect();
    let (deals, pipeline, win) = profile_totals(&accounts);
    let stats = [
        ("Accounts", accounts.len().to_string()),
        ("Open deals", deals.to_string()),
        ("Pipeline", format!("${}", format_money(pipeline))),
        ("Avg. win", format!("{win}%")),
    ];
    Ok(view! {
        <div class="flex items-center gap-3 p-5 shadow-[inset_0_-1px_0_var(--line-strong)]">
            <img
                src=(person.avatar)
                alt=""
                class="size-[50px] shrink-0 rounded-full bg-(--avatar-bg) shadow-[0px_6.25px_6.25px_0px_rgba(15,15,15,0.24),0px_0px_0px_1.563px_var(--border)]"
            >
            <div class="flex min-w-0 flex-col gap-2">
                <h2 class="truncate">(person.name)</h2>
                <span class="caption-style text-soft block truncate">(owner_role(person.name))</span>
            </div>
        </div>

        section(
            title: "Contact",
            window: false,
            <div class="lead-style flex flex-wrap items-center gap-x-4 gap-y-3">
                <a href=(format!("mailto:{email}")) class="hover:text-soft ease-power3-in-out flex items-center gap-1 transition-colors duration-150">
                    icon(data: icons::MAIL_04, attrs: attributes! { aria-hidden="true" class="text-soft size-3" })
                    (email)
                </a>
                <a href=(format!("tel:{tel}")) class="hover:text-soft ease-power3-in-out flex items-center gap-1 transition-colors duration-150">
                    icon(data: icons::PHONE, attrs: attributes! { aria-hidden="true" class="text-soft size-3" })
                    (phone)
                </a>
            </div>
        )

        section(
            title: if me { "Team pipeline" } else { "Pipeline" },
            window: false,
            <div class="grid grid-cols-2 gap-2">
                for (label, value) in stats {
                    <div class="border-line-strong flex flex-col gap-3 rounded-lg border p-[11px]">
                        <span class="caption-style text-soft block">(label)</span>
                        <span class="lead-style block tabular-nums">(value)</span>
                    </div>
                }
            </div>
        )

        <section class="flex flex-col gap-4 p-5">
            <h4 class="eyebrow-style font-normal">(if me { "Team accounts" } else { "Accounts" })</h4>
            if accounts.is_empty() {
                <span class="caption-style text-subtle block">"No accounts assigned yet."</span>
            } else {
                <ul class="-mx-2 flex flex-col gap-0.5">
                    for company in accounts.iter().copied() {
                        <li>
                            <a
                                (link_attrs(cx, filters.href_with_company(company.id), prefetch_mode(cx)))
                                aria-label=(format!("Open {} details", company.name))
                                class=(format!("{} w-full justify-start gap-3 rounded-lg p-2 text-left text-[14px] font-normal whitespace-normal text-foreground hover:bg-white/4", button::BASE))
                            >
                                <span class="bg-muted flex size-8 shrink-0 items-center justify-center rounded-lg shadow-[0px_0px_0px_1px_var(--border)]">
                                    company_logo(company: company, alt: String::new(), class: "size-4")
                                </span>
                                <span class="flex min-w-0 flex-1 flex-col gap-1">
                                    <span class="truncate">(company.name)</span>
                                    <span class="caption-style text-subtle truncate">
                                        (company.open_deals) " open deals · "
                                        (company.tags.iter().map(|t| t.label()).collect::<Vec<_>>().join(", "))
                                    </span>
                                </span>
                                <span class="flex shrink-0 flex-col items-end gap-1.5 tabular-nums">
                                    <span class="flex items-center gap-1">
                                        <span class="text-muted-foreground">"$"</span>
                                        (format_money(company.pipeline_value))
                                    </span>
                                    segment_bar(percent: company.win_probability, width: "w-[60px]")
                                </span>
                            </a>
                        </li>
                    }
                </ul>
            }
        </section>
    })
}
