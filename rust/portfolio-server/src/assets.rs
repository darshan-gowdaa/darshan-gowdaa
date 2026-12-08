pub const FAVICON_AVIF: &[u8] = include_bytes!("../../../nextjs/public/favicon.avif");
pub const OG_IMAGE_AVIF: &[u8] = include_bytes!("../../../nextjs/public/og-image.avif");
pub const LLMS_TXT: &str = include_str!("../../../nextjs/public/llms.txt");
pub const STYLES_CSS: &str = include_str!("../assets/styles.css");
pub const WASM_JS: &str = include_str!("../assets/pkg/portfolio_wasm.js");
pub const WASM_BG: &[u8] = include_bytes!("../assets/pkg/portfolio_wasm_bg.wasm");

pub const IMAGE_ASSETS: &[(&str, &[u8])] = &[
    (
        "MeetMaxxing-thumbnail.avif",
        include_bytes!("../../../nextjs/src/assets/MeetMaxxing-thumbnail.avif"),
    ),
    (
        "admin-portal-backend-thumbnail.avif",
        include_bytes!("../../../nextjs/src/assets/admin-portal-backend-thumbnail.avif"),
    ),
    (
        "axiom-pulse-clone-thumbnail.avif",
        include_bytes!("../../../nextjs/src/assets/axiom-pulse-clone-thumbnail.avif"),
    ),
    (
        "eduworld-thumbnail.avif",
        include_bytes!("../../../nextjs/src/assets/eduworld-thumbnail.avif"),
    ),
    (
        "expense-tracker-thumbnail.avif",
        include_bytes!("../../../nextjs/src/assets/expense-tracker-thumbnail.avif"),
    ),
    (
        "headlines-hub-thumbnail.avif",
        include_bytes!("../../../nextjs/src/assets/headlines-hub-thumbnail.avif"),
    ),
    (
        "login-dashboard-thumbnail.avif",
        include_bytes!("../../../nextjs/src/assets/login-dashboard-thumbnail.avif"),
    ),
    (
        "petrol-bunk-management-thumbnail.avif",
        include_bytes!("../../../nextjs/src/assets/petrol-bunk-management-thumbnail.avif"),
    ),
    (
        "profile-picture.avif",
        include_bytes!("../../../nextjs/src/assets/profile-picture.avif"),
    ),
    (
        "speechifier-thumbnail.avif",
        include_bytes!("../../../nextjs/src/assets/speechifier-thumbnail.avif"),
    ),
    (
        "wsl-hadoop-installer-thumbnail.avif",
        include_bytes!("../../../nextjs/src/assets/wsl-hadoop-installer-thumbnail.avif"),
    ),
    (
        "zapier-clone-thumbnail.avif",
        include_bytes!("../../../nextjs/src/assets/zapier-clone-thumbnail.avif"),
    ),
];

pub fn lookup_image_asset(name: &str) -> Option<&'static [u8]> {
    IMAGE_ASSETS
        .iter()
        .find(|(asset_name, _)| *asset_name == name)
        .map(|(_, bytes)| *bytes)
}
