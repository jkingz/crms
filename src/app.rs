mod healthz;

use topcoat::{
    Result,
    asset::{AssetBundle, RouterBuilderAssetExt},
    context::Cx,
    icon::icon,
    router::{Router, Slot, layout, module_router, page},
    runtime::RuntimeLayer,
    tailwind,
    view::{View, attributes, view},
};

/// Builds the application's router.
pub fn router() -> Router {
    // The pages and layouts of this module and its submodules, with paths derived
    // from the module tree.
    module_router!()
        .assets(AssetBundle::load().unwrap())
        // Lets the browser runtime rerun pages; register it after other layers.
        .layer(RuntimeLayer::new())
        .build()
}

#[layout]
async fn root(cx: &Cx, slot: Slot<'_>) -> Result<impl View> {
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8">
                <meta name="viewport" content="width=device-width, initial-scale=1">
                <title>"crms"</title>
                <link rel="stylesheet" href=(tailwind::stylesheet!())>
                topcoat::runtime::script()
                topcoat::dev::script()
            </head>
            <body>(slot)</body>
        </html>
    })
}

#[page]
async fn home(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <main class="mx-auto max-w-2xl px-4 py-16">
            <h1 class="text-3xl font-bold">
                icon(
                    data: crate::icons::SPARKLE,
                    attrs: attributes! { class="inline-block" }
                )
                " "
                "crms"
            </h1>
            <p class="mt-4">
                "Edit "
                <code>"src/app.rs"</code>
                " and save to see your changes."
            </p>
        </main>
    })
}
