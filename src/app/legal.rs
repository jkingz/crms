//! `/privacy` and `/terms`: public pages, linked from the landing footer and sign-up (#79).
//! Plain-language text, not legal advice: have it reviewed before real customer data goes in.

use topcoat::{
    Result,
    context::Cx,
    icon::icon,
    metadata::Metadata,
    router::page,
    view::{Child, View, attributes, component, view},
};

use crate::{
    app::{button, gate, theme::theme_toggle},
    features::users::MAX_SESSION_DAYS,
    icons,
};

/// Who runs CRMS and answers privacy and deletion requests.
pub const OPERATOR: &str = "King Rule";
pub const CONTACT_EMAIL: &str = "jfkrule@gmail.com";
pub const CONTACT_HREF: &str = "mailto:jfkrule@gmail.com";
/// Whose law the Terms are under.
const JURISDICTION: &str = "the Philippines";

#[page("/privacy", with(Metadata::new().title("Privacy · CRMS")))]
async fn privacy(cx: &Cx) -> Result<impl View> {
    let session_days = MAX_SESSION_DAYS.to_string();
    Ok(view! {
        legal_page(title: "Privacy",
            section(heading: "Who runs CRMS",
                <p>"CRMS is run by " (OPERATOR) ". Questions about your data go to " <a href=(CONTACT_HREF) class="text-foreground underline underline-offset-2">(CONTACT_EMAIL)</a> "."</p>
            )
            section(heading: "What is stored",
                <ul class="flex list-disc flex-col gap-2 pl-5">
                    <li>"Your account: your name, your email and your password as an Argon2id hash. The password itself is never stored."</li>
                    <li>"Your sessions: a cookie holding a random token, and on our side only a hash of it. A session ends " (session_days) " days after sign-in at the latest, or sooner when you sign out or stop using it."</li>
                    <li>"Your theme: a " <code>"theme"</code> " cookie saying light or dark, kept for a year once you pick one."</li>
                    <li>"Your sidebar: a " <code>"nav"</code> " cookie saying you hid it, kept for a year until you show it again."</li>
                    <li>"What you add: Companies and their logos, Deals, Contacts (names, job titles, emails and phone numbers) and Activities. Also which Workspaces you belong to and which Notifications you have read."</li>
                    <li>"Phone calls, only in a Workspace with call intake connected: the caller's number, the transcript, and the summary and next step made from it."</li>
                    <li>"Attempt limits: your IP address, and the email you sign in with, are counted in memory to limit repeated sign-in, sign-up, password reset and demo attempts. They are not written to the database, and are cleared when the app restarts."</li>
                </ul>
            )
            section(heading: "Where it is kept",
                <p>"The app runs on Vercel (Virginia), and everything above is stored in a Neon Postgres database (Oregon), both in the United States. CRMS loads no analytics, advertising or third-party scripts, and sets no cookies but the three above."</p>
            )
            section(heading: "Who else it is sent to",
                <ul class="flex list-disc flex-col gap-2 pl-5">
                    <li>"Resend delivers our emails: the links that verify your address, reset your password or invite someone. It gets the address each one goes to, and an invite names the Admin who sent it and their email."</li>
                    <li>"Google's Gemini reads the transcript of each phone call, along with the names of the Workspace's Companies. CRMS uses its free tier, where Google may use what it is sent to improve its products and people at Google may read it. Without call intake, nothing goes to Google."</li>
                    <li>"Slack or Discord, if a channel is connected to call intake, gets one line per call: the Company, the caller's name or number, and the next step."</li>
                </ul>
            )
            section(heading: "Who can see it",
                <p>"Only the Members of your Workspace see and can edit what is in it. Signing up creates a Workspace of your own, and an Admin can invite others into it. " (OPERATOR) " can also reach the database, to run CRMS and fix it. Don't add real customer data while CRMS is in preview."</p>
            )
            section(heading: "Deleting your data",
                <p>"Email " <a href=(CONTACT_HREF) class="text-foreground underline underline-offset-2">(CONTACT_EMAIL)</a> " from the address you signed up with, and your account and sessions will be deleted. If you are the only Member of a Workspace, it is deleted too, with everything in it. What you added to a Workspace you share stays with that team. Until you ask, your data is kept."</p>
                <p>"If a team using CRMS has your details, as a Contact or a caller, write to the same address to have them deleted."</p>
            )
        )
    })
}

#[page("/terms", with(Metadata::new().title("Terms · CRMS")))]
async fn terms(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        legal_page(title: "Terms",
            section(heading: "The service",
                <p>"CRMS is run by " (OPERATOR) " and is free while it is in preview. It may change, lose data or stop at any time, and is provided as is, without warranties."</p>
            )
            section(heading: "Your account",
                <p>"Keep your password to yourself. The Members of your Workspace can see and edit everything in it, so invite only people you trust with it, and add only data you are allowed to share with them. Don't add real customer data while CRMS is in preview."</p>
            )
            section(heading: "Fair use",
                <p>"Don't try to break, overload or get around the limits of the service, or to reach data you weren't given. Accounts that do may be removed."</p>
            )
            section(heading: "Liability",
                <p>"As far as the law allows, " (OPERATOR) " is not liable for any loss from using CRMS or from it being unavailable."</p>
            )
            section(heading: "Law and contact",
                <p>"These terms are governed by the law of " (JURISDICTION) ". Questions go to " <a href=(CONTACT_HREF) class="text-foreground underline underline-offset-2">(CONTACT_EMAIL)</a> "."</p>
            )
        )
    })
}

/// A readable column with the landing page's header, for the public text pages.
#[component]
async fn legal_page(
    cx: &Cx,
    title: &'static str,
    #[default] child: Child<'_>,
) -> Result<impl View> {
    Ok(view! {
        <div class="flex min-h-dvh flex-col">
            <header class="border-border flex shrink-0 items-center justify-between gap-2 border-b px-4 py-[14px] sm:px-6">
                <a href=(gate::WELCOME) class="flex items-center gap-2 rounded-lg outline-none focus-visible:ring-2 focus-visible:ring-ring">
                    icon(data: icons::LOGO, attrs: attributes! { aria-hidden="true" class="size-8 shrink-0 overflow-visible" })
                    <span class="lead-style font-medium">"CRMS"</span>
                </a>
                <nav aria-label="Account" class="flex items-center gap-1">
                    theme_toggle()
                    <a href="/sign-in" class=(button::ghost_sm())>"Sign in"</a>
                    <a href="/sign-up" class=(button::primary_sm())>"Sign up"</a>
                </nav>
            </header>
            <main class="mx-auto flex w-full max-w-[68ch] flex-1 flex-col gap-10 px-4 py-16 sm:py-24">
                <h1 class="font-display text-[36px] leading-[1.05] tracking-[-0.02em]">(title)</h1>
                (child)
            </main>
        </div>
    })
}

#[component]
async fn section(cx: &Cx, heading: &'static str, #[default] child: Child<'_>) -> Result<impl View> {
    Ok(view! {
        <section class="text-soft flex flex-col gap-3 text-[14px] leading-[1.6] [&_p]:leading-[1.6]">
            <h2 class="h2-style text-foreground">(heading)</h2>
            (child)
        </section>
    })
}
