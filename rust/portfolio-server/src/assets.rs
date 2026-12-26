pub const FAVICON_AVIF: &[u8] = include_bytes!("../../../nextjs/public/favicon.avif");
pub const OG_IMAGE_AVIF: &[u8] = include_bytes!("../../../nextjs/public/og-image.avif");
pub const LLMS_TXT: &str = include_str!("../../../nextjs/public/llms.txt");
pub const STYLES_CSS: &str = include_str!("../assets/styles.css");
pub const FONTS_CSS: &str = include_str!("../assets/fonts/fonts.css");
pub const WASM_JS: &str = include_str!("../assets/pkg/portfolio_wasm.js");
pub const WASM_BG: &[u8] = include_bytes!("../assets/pkg/portfolio_wasm_bg.wasm");

pub const IMAGE_ASSETS: &[(&str, &[u8])] = &[
    (
        "profile-560.avif",
        include_bytes!("../assets/profile-560.avif"),
    ),
    (
        "profile-800.avif",
        include_bytes!("../assets/profile-800.avif"),
    ),
    (
        "MeetMaxxing-thumbnail.avif",
        include_bytes!("../../../nextjs/src/assets/MeetMaxxing-thumbnail.avif"),
    ),
    (
        "admin-portal-backend-thumbnail.avif",
        include_bytes!("../../../nextjs/src/assets/admin-portal-backend-thumbnail.avif"),
    ),
    (
        "aero-smelter-thumbnail.avif",
        include_bytes!("../../../nextjs/src/assets/aero-smelter-thumbnail.avif"),
    ),
    (
        "axiom-pulse-clone-thumbnail.avif",
        include_bytes!("../../../nextjs/src/assets/axiom-pulse-clone-thumbnail.avif"),
    ),
    (
        "calculator-rs-thumbnail.avif",
        include_bytes!("../../../nextjs/src/assets/calculator-rs-thumbnail.avif"),
    ),
    (
        "deepfake-rppg-thumbnail.avif",
        include_bytes!("../../../nextjs/src/assets/deepfake-rppg-thumbnail.avif"),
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
        "nobloat-tv-launcher-thumbnail.avif",
        include_bytes!("../../../nextjs/src/assets/nobloat-tv-launcher-thumbnail.avif"),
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
        "scholar-xtract-thumbnail.avif",
        include_bytes!("../../../nextjs/src/assets/scholar-xtract-thumbnail.avif"),
    ),
    (
        "speechifier-thumbnail.avif",
        include_bytes!("../../../nextjs/src/assets/speechifier-thumbnail.avif"),
    ),
    (
        "splitstay-thumbnail.avif",
        include_bytes!("../../../nextjs/src/assets/splitstay-thumbnail.avif"),
    ),
    (
        "stress-lens-thumbnail.avif",
        include_bytes!("../../../nextjs/src/assets/stress-lens-thumbnail.avif"),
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

pub const FONT_ASSETS: &[(&str, &[u8])] = &[
    (
        "outfit-836b5877f089.woff2",
        include_bytes!("../assets/fonts/outfit-836b5877f089.woff2"),
    ),
    (
        "outfit-a98bd92496b6.woff2",
        include_bytes!("../assets/fonts/outfit-a98bd92496b6.woff2"),
    ),
    (
        "raleway-15df53a1ea45.woff2",
        include_bytes!("../assets/fonts/raleway-15df53a1ea45.woff2"),
    ),
    (
        "raleway-86ab9a32bd52.woff2",
        include_bytes!("../assets/fonts/raleway-86ab9a32bd52.woff2"),
    ),
    (
        "raleway-425ba9eeb861.woff2",
        include_bytes!("../assets/fonts/raleway-425ba9eeb861.woff2"),
    ),
    (
        "raleway-341ec48fcf28.woff2",
        include_bytes!("../assets/fonts/raleway-341ec48fcf28.woff2"),
    ),
    (
        "raleway-0f528fb740c6.woff2",
        include_bytes!("../assets/fonts/raleway-0f528fb740c6.woff2"),
    ),
    (
        "robotoflex-9f4cb5202caf.woff2",
        include_bytes!("../assets/fonts/robotoflex-9f4cb5202caf.woff2"),
    ),
    (
        "robotoflex-b84f4d0af99c.woff2",
        include_bytes!("../assets/fonts/robotoflex-b84f4d0af99c.woff2"),
    ),
    (
        "robotoflex-179082b25111.woff2",
        include_bytes!("../assets/fonts/robotoflex-179082b25111.woff2"),
    ),
    (
        "robotoflex-edca93b2cdc5.woff2",
        include_bytes!("../assets/fonts/robotoflex-edca93b2cdc5.woff2"),
    ),
    (
        "robotoflex-a99c30301993.woff2",
        include_bytes!("../assets/fonts/robotoflex-a99c30301993.woff2"),
    ),
    (
        "robotoflex-ac8878fc4316.woff2",
        include_bytes!("../assets/fonts/robotoflex-ac8878fc4316.woff2"),
    ),
];

pub fn lookup_image_asset(name: &str) -> Option<&'static [u8]> {
    IMAGE_ASSETS
        .iter()
        .find(|(asset_name, _)| *asset_name == name)
        .map(|(_, bytes)| *bytes)
}

#[cfg(test)]
mod tests {
    use super::lookup_image_asset;
    use portfolio_core::data::PROJECTS;

    #[test]
    fn all_project_images_are_embedded() {
        for project in PROJECTS {
            let name = project
                .image_path
                .strip_prefix("/assets/")
                .unwrap_or(project.image_path);
            let bytes = lookup_image_asset(name)
                .unwrap_or_else(|| panic!("missing embedded image asset: {name}"));
            assert!(!bytes.is_empty(), "empty embedded image asset: {name}");
        }
    }
}
