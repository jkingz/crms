//! The Owner Profile sheet, for an Owner or the Current User.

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
    features::{
        companies::{
            Company, Filters, Owner, OwnerDetails, companies, format_money, owner_details,
            profile_accounts, profile_totals,
        },
        db::WorkspaceId,
        users::User,
    },
    icons,
};

/// Whose profile the sheet shows.
#[derive(Clone)]
pub enum Person {
    Owner(Owner),
    CurrentUser(User),
}

#[component]
pub async fn owner_profile(
    cx: &Cx,
    person: Option<Person>,
    filters: Filters,
    /// The Workspace whose Companies the profile lists.
    workspace: WorkspaceId,
) -> Result<impl View> {
    let close = filters.href();
    let open = person.is_some();
    let owner = match &person {
        Some(Person::Owner(o)) => Some(o.name.clone()),
        _ => None,
    };
    let me = open && owner.is_none();
    // The Current User's own come with their session.
    let details = match &person {
        Some(Person::Owner(o)) => owner_details(workspace, &o.name).await?,
        Some(Person::CurrentUser(u)) => Some(OwnerDetails {
            title: u.title.clone(),
            email: u.email.clone(),
            phone: None,
        }),
        None => None,
    };
    let accounts = if open {
        profile_accounts(companies(workspace).await?, owner.as_deref())
    } else {
        Vec::new()
    };
    // "Filter table by owner" shows this Owner's rows; the Current User's button shows all.
    let show = Filters {
        owner,
        ..filters.clone()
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
            open: open,
            title: if me { "My Profile" } else { "Owner Profile" },
            glyph: icons::USERS,
            close: close.clone(),
            close_label: "Close profile",
            width: "sm:w-[480px]",
            if let (Some(person), Some(details)) = (person, details) {
                <div class="min-h-0 flex-1 overflow-y-auto">
                    profile_body(person: person, details: details, me: me, accounts: accounts.clone(), filters: filters)
                </div>
            } else {
                <div class="flex-1"></div>
            }
            <div class=(FOOTER)>
                <a (link_attrs(cx, close, prefetch_mode(cx))) class=(button::subtle_sm())>"Close"</a>
                if !accounts.is_empty() {
                    <a (link_attrs(cx, show, prefetch_mode(cx))) class=(button::primary_sm())>(action)</a>
                }
            </div>
        )
    })
}

#[component]
async fn profile_body(
    cx: &Cx,
    person: Person,
    details: OwnerDetails,
    me: bool,
    accounts: Vec<Company>,
    filters: Filters,
) -> Result<impl View> {
    let OwnerDetails {
        title,
        email,
        phone,
    } = details;
    let name = match &person {
        Person::Owner(o) => o.name.clone(),
        Person::CurrentUser(u) => u.name.clone(),
    };
    let initial = name
        .chars()
        .next()
        .unwrap_or_default()
        .to_uppercase()
        .to_string();
    let (deals, pipeline, win) = profile_totals(&accounts);
    let stats = [
        ("Accounts", accounts.len().to_string()),
        ("Open deals", deals.to_string()),
        ("Pipeline", format!("${}", format_money(pipeline))),
        ("Avg. win", format!("{win}%")),
    ];
    Ok(view! {
        <div class="flex items-center gap-3 p-5 shadow-[inset_0_-1px_0_var(--line-strong)]">
            if let Person::Owner(Owner { avatar: Some(avatar), .. }) = &person {
                <img
                    src=(*avatar)
                    alt=""
                    class="size-[50px] shrink-0 rounded-full bg-(--avatar-bg) shadow-[0px_6.25px_6.25px_0px_rgba(15,15,15,0.24),0px_0px_0px_1.563px_var(--border)]"
                >
            } else {
                <span
                    aria-hidden="true"
                    class="h2-style text-soft flex size-[50px] shrink-0 items-center justify-center rounded-full bg-(--avatar-bg) shadow-[0px_6.25px_6.25px_0px_rgba(15,15,15,0.24),0px_0px_0px_1.563px_var(--border)]"
                >(initial)</span>
            }
            <div class="flex min-w-0 flex-col gap-2">
                <h2 class="truncate">(name.as_str())</h2>
                <span class="caption-style text-soft block truncate">(title.as_str())</span>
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
                if let Some(phone) = &phone {
                    <a href=(format!("tel:{}", phone.chars().filter(|c| c.is_ascii_digit() || *c == '+').collect::<String>())) class="hover:text-soft ease-power3-in-out flex items-center gap-1 transition-colors duration-150">
                        icon(data: icons::PHONE, attrs: attributes! { aria-hidden="true" class="text-soft size-3" })
                        (phone.as_str())
                    </a>
                }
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
                    for company in accounts.iter() {
                        <li>
                            <a
                                (link_attrs(cx, filters.href_with_company(&company.id), prefetch_mode(cx)))
                                aria-label=(format!("Open {} details", company.name))
                                class=(format!("{} w-full justify-start gap-3 rounded-lg p-2 text-left text-[14px] font-normal whitespace-normal text-foreground hover:bg-ink/4", button::BASE))
                            >
                                <span class="bg-muted flex size-8 shrink-0 items-center justify-center rounded-lg shadow-[0px_0px_0px_1px_var(--border)]">
                                    company_logo(company: company, alt: String::new(), class: "size-4")
                                </span>
                                <span class="flex min-w-0 flex-1 flex-col gap-1">
                                    <span class="truncate">(company.name.as_str())</span>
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
