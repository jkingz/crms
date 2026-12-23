//! The Notifications popover from the header's bell.
//! A native `popover` anchored to the bell. Signals hold the unread bits and count, so marking
//! read updates the dots and count in place; a procedure stores it for the Current User.

use topcoat::{
    Result,
    context::Cx,
    icon::icon,
    runtime::{Event, Signal, link_attrs, prefetch_mode, procedure, signal},
    view::{View, attributes, component, view},
};

use crate::{
    app::{button, companies::company_logo, gate},
    features::{
        companies::{Company, Filters, Owner, companies, owner_of, owners},
        notifications::{Notification, mark_all_read, mark_read, notifications as stored},
        users::User,
    },
    icons,
};

/// Below the bell, right edges aligned, kept 1rem inside the viewport.
const POSITION: &str = "position-anchor: --notifications; inset: auto; margin: 0; top: calc(anchor(bottom) + 8px); right: min(anchor(right), calc(100vw - 1rem - min(400px, 100vw - 2rem)))";

const TAB: &str = "group caption-style text-subtle hover:text-soft focus-visible:text-foreground aria-selected:border-foreground aria-selected:text-foreground -mb-px grid cursor-pointer border-b border-transparent py-3 text-center transition-[color,border-color] duration-150 ease-power3-out outline-none select-none";

#[procedure]
async fn mark_notification_read(cx: &Cx, id: i64) -> Result<()> {
    // The Demo User is read-only: their marks show only until the page reloads.
    let user = gate::signed_in(cx).await?;
    if !user.is_demo() {
        mark_read(user.workspace, user.id, id).await?;
    }
    Ok(())
}

#[procedure]
async fn mark_all_notifications_read(cx: &Cx) -> Result<()> {
    let user = gate::signed_in(cx).await?;
    if !user.is_demo() {
        mark_all_read(user.workspace, user.id).await?;
    }
    Ok(())
}

#[component]
pub async fn notifications(cx: &Cx, user: &User, filters: Filters) -> Result<impl View> {
    let list = stored(user.workspace, user.id).await?;
    let companies = companies(user.workspace).await?;
    let members = owners(user.workspace).await?;
    let empty = list.is_empty();
    // Bit i is set while the i-th listed Notification is unread.
    let bits = list
        .iter()
        .enumerate()
        .fold(0u64, |bits, (i, n)| bits | u64::from(n.unread) << i);
    let unread = signal(cx, move || bits);
    let count = signal(cx, || unread.get_untracked().count_ones() as usize);
    let only_unread = signal(cx, || false);
    Ok(view! {
        <button
            type="button"
            popovertarget="notifications"
            style="anchor-name: --notifications"
            class=(format!("{} relative [&:has(+:popover-open)]:bg-muted", button::secondary_icon()))
        >
            icon(data: icons::BELL, attrs: attributes! { aria-hidden="true" class="size-3.5" })
            <span class="sr-only">
                "Notifications"
                <span :hidden=$(count.get() == 0usize)>", " $(count.get()) " unread"</span>
            </span>
            <span
                aria-hidden="true"
                :hidden=$(count.get() == 0usize)
                class="bg-danger ring-secondary absolute top-[7px] right-[7px] size-1.5 rounded-full ring-2"
            ></span>
        </button>
        <div
            id="notifications"
            popover="auto"
            aria-labelledby="notifications-title"
            style=(POSITION)
            class="border-line-strong bg-popover text-popover-foreground shadow-overlay w-[min(400px,calc(100vw-2rem))] origin-top-right scale-[0.97] overflow-hidden rounded-xl border p-0 opacity-0 outline-none transition-[opacity,scale,display,overlay] transition-discrete duration-150 ease-power3-in open:scale-100 open:opacity-100 open:duration-200 open:ease-power3-out starting:open:scale-[0.97] starting:open:opacity-0"
        >
            <div class="flex h-14 items-center justify-between gap-2 px-4">
                <div class="flex items-center gap-2">
                    <h2 id="notifications-title">"Notifications"</h2>
                    <span
                        :hidden=$(count.get() == 0usize)
                        class="caption-style bg-muted text-chip inline-flex h-4 min-w-6 shrink-0 items-center justify-center rounded-full border-[0.5px] border-(--count-border) px-1 text-center shadow-[0px_0px_0px_0.5px_var(--count-edge)]"
                    >
                        sliding_digit(value: &count)
                    </span>
                </div>
                <button
                    type="button"
                    :disabled=$(count.get() == 0usize)
                    @click=$(async |_e| {
                        unread.set(0u64);
                        count.set(0usize);
                        mark_all_notifications_read().await;
                    })
                    class=(format!("{} -mr-1.5 disabled:pointer-events-none disabled:opacity-50", button::ghost_sm()))
                >
                    "Mark all as read"
                </button>
            </div>

            <div role="tablist" class="border-line-strong flex items-center gap-4 border-b px-4">
                <button
                    type="button"
                    role="tab"
                    :aria-selected=$(if only_unread.get() { "false" } else { "true" })
                    @click=$(|_e| only_unread.set(false))
                    class=(TAB)
                >
                    <span aria-hidden="true" class="invisible col-start-1 row-start-1 font-medium">"All"</span>
                    <span class="col-start-1 row-start-1 group-aria-selected:font-medium">"All"</span>
                </button>
                <button
                    type="button"
                    role="tab"
                    :aria-selected=$(if only_unread.get() { "true" } else { "false" })
                    @click=$(|_e| only_unread.set(true))
                    class=(TAB)
                >
                    <span aria-hidden="true" class="invisible col-start-1 row-start-1 font-medium">"Unread"</span>
                    <span class="col-start-1 row-start-1 group-aria-selected:font-medium">"Unread"</span>
                </button>
            </div>

            <div :hidden=$(if only_unread.get() { count.get() == 0usize } else { empty }) class="max-h-[min(420px,60dvh)] overflow-y-auto">
                <ul class="flex flex-col gap-0.5 p-1.5">
                    for (i, n) in list.iter().enumerate() {
                        notification_item(
                            index: i,
                            id: n.id,
                            notification: n,
                            company: companies.iter().find(|c| Some(&c.id) == n.company_id.as_ref()),
                            actor: n.actor.as_deref().map(|name| owner_of(&members, name)),
                            unread: &unread,
                            count: &count,
                            only_unread: &only_unread,
                            href: n.company_id.as_deref().map_or_else(|| "/intake".to_owned(), |c| filters.href_with_company(c)),
                        )
                    }
                </ul>
            </div>
            <div :hidden=$(if only_unread.get() { count.get() != 0usize } else { if empty { false } else { true } }) class="flex flex-col items-center gap-2 px-6 py-12 text-center">
                <span class="bg-muted flex size-10 items-center justify-center rounded-full shadow-[0px_0px_0px_1px_var(--border)]">
                    icon(data: icons::BELL, attrs: attributes! { aria-hidden="true" class="text-soft size-4" })
                </span>
                <span class="lead-style mt-1 block font-medium">"You’re all caught up"</span>
                <span class="caption-style text-subtle block">"New mentions and deal updates will show up here."</span>
            </div>
        </div>
    })
}

#[component]
async fn notification_item(
    cx: &Cx,
    index: usize,
    id: i64,
    notification: &Notification,
    company: Option<&Company>,
    actor: Option<Owner>,
    unread: &Signal<u64>,
    count: &Signal<usize>,
    only_unread: &Signal<bool>,
    href: String,
) -> Result<impl View> {
    let bit = 1u64 << index;
    Ok(view! {
        <li :hidden=$(if only_unread.get() { unread.get() / bit % 2u64 == 0u64 } else { false }) class="relative">
            // Marks it read, closes the popover, then opens the Company (or Intake, for its alert).
            <a
                (link_attrs(cx, href, prefetch_mode(cx)))
                :data-unread=$(unread.get() / bit % 2u64 == 1u64)
                @click=$(async |_e: Event| {
                    if unread.get() / bit % 2u64 == 1u64 {
                        unread.set(unread.get() - bit);
                        count.decrement();
                        mark_notification_read(id).await;
                    }
                })
                onclick="this.closest('[popover]').hidePopover()"
                class=(format!("{} data-unread:bg-ink/2 data-unread:hover:bg-ink/5 p-3", button::ITEM))
            >
                <span class="relative mt-px shrink-0">
                    if let Some(actor) = &actor {
                        if let Some(avatar) = actor.avatar {
                            <img src=(avatar) alt="" class="size-8 shrink-0 rounded-full bg-(--avatar-bg) outline-1 -outline-offset-1 outline-ink/10">
                        } else {
                            <span aria-hidden="true" class="text-soft flex size-8 shrink-0 items-center justify-center rounded-full bg-(--avatar-bg) font-medium outline-1 -outline-offset-1 outline-ink/10">(actor.initial())</span>
                        }
                        if let Some(company) = company {
                            <span class="bg-muted ring-popover absolute -right-1 -bottom-1 flex size-4 shrink-0 items-center justify-center overflow-hidden rounded-[5px] shadow-[0px_0px_0px_1px_var(--border)] ring-2">
                                company_logo(company: company, alt: String::new(), class: "size-[60%]")
                            </span>
                        }
                    } else if let Some(company) = company {
                        <span class="bg-muted flex size-8 shrink-0 items-center justify-center overflow-hidden rounded-lg shadow-[0px_0px_0px_1px_var(--border)]">
                            company_logo(company: company, alt: String::new(), class: "size-[60%]")
                        </span>
                    } else {
                        <span class="bg-muted text-soft flex size-8 shrink-0 items-center justify-center rounded-lg shadow-[0px_0px_0px_1px_var(--border)]">
                            icon(data: icons::PHONE_CALL, attrs: attributes! { aria-hidden="true" class="size-4" })
                        </span>
                    }
                </span>
                <span class="flex min-w-0 flex-1 flex-col gap-2 pr-4">
                    <span class="p-style text-soft block">
                        if let Some(actor) = &actor {
                            <span class="text-foreground font-medium">(actor.name.as_str()) " "</span>
                        }
                        (notification.message.as_str())
                    </span>
                    if let Some(quote) = notification.quote.as_deref() {
                        <span class="p-style border-line-strong text-soft block rounded-lg border bg-ink/3 px-3 py-2">(quote)</span>
                    }
                    <span class="caption-style text-subtle flex items-center gap-1.5">
                        (notification.time.as_str())
                        if let Some(company) = company {
                            <span aria-hidden="true" class="bg-subtle size-0.5 rounded-full"></span>
                            (company.name.as_str())
                        }
                    </span>
                </span>
                <span :hidden=$(unread.get() / bit % 2u64 == 0u64) class="sr-only">"Unread"</span>
            </a>
            <span
                aria-hidden="true"
                :hidden=$(unread.get() / bit % 2u64 == 0u64)
                class="bg-danger pointer-events-none absolute top-4 right-3 size-1.5 rounded-full"
            ></span>
        </li>
    })
}

/// A sliding number for one digit: a 0–9 column slid by CSS with a springy curve.
#[component]
async fn sliding_digit(cx: &Cx, value: &Signal<usize>) -> Result<impl View> {
    Ok(view! {
        <span class="relative inline-block h-[1em] w-[0.92ch] overflow-hidden leading-none tabular-nums">
            <span
                aria-hidden="true"
                :style=$({
                    let n = value.get();
                    raw!("'translate: 0 -' + ${n} + 'em'", format!("translate: 0 -{n}em"))
                })
                class="absolute inset-x-0 top-0 flex flex-col items-center transition-[translate] duration-500 ease-[cubic-bezier(0.34,1.56,0.64,1)]"
            >
                for d in 0..10 {
                    <span class="h-[1em]">(d)</span>
                }
            </span>
            <span class="sr-only">$(value.get())</span>
        </span>
    })
}
