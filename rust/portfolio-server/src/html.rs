use crate::icons::{
    arrow_right_svg, arrow_up_svg, paper_plane_svg, svg_icon, svg_icon_parts, svg_use,
    EXTERNAL_LINK_BODY, PLAY_BODY,
};
use portfolio_core::{
    person_schema, profile_schema, website_schema, CERTIFICATIONS, CONTACT_DETAILS,
    CONTACT_SOCIAL_LINKS, HERO_SOCIAL_LINKS, NAV_LINKS, PAGE_DESCRIPTION, PAGE_TITLE, PROJECTS,
    SKILLS, TIMELINE_ITEMS,
};
use std::fmt::Write;

pub struct RenderConfig<'a> {
    pub site_url: &'a str,
    pub gtm_id: &'a str,
    pub ga_id: &'a str,
    pub google_verification: &'a str,
    pub emailjs_service_id: Option<&'a str>,
    pub emailjs_template_id: Option<&'a str>,
    pub emailjs_public_key: Option<&'a str>,
    pub date_modified_iso: &'a str,
}

fn escape_html(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

pub fn render_portfolio_page(cfg: &RenderConfig<'_>) -> String {
    let person_json = person_schema(cfg.site_url).to_string();
    let website_json = website_schema(cfg.site_url).to_string();
    let profile_json = profile_schema(cfg.site_url, cfg.date_modified_iso).to_string();

    let mut html = String::with_capacity(32 * 1024);
    let _ = write!(
        html,
        r##"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover" />
  <meta name="theme-color" content="#050505" />
  <meta name="color-scheme" content="dark" />
  <title>{title}</title>
  <meta name="description" content="{desc}" />
  <meta name="author" content="Darshan Gowda G S" />
  <meta name="robots" content="index, follow, max-video-preview:-1, max-image-preview:large, max-snippet:-1" />
  <meta name="google-site-verification" content="{verif}" />
  <link rel="canonical" href="{site_url}" />
  <link rel="icon" type="image/avif" href="/favicon.avif" />
  <link rel="apple-touch-icon" href="/favicon.avif" />
  <meta property="og:type" content="website" />
  <meta property="og:url" content="{site_url}" />
  <meta property="og:title" content="{title}" />
  <meta property="og:description" content="Full-Stack Developer &amp; Data Analytics Student. MERN stack expert building scalable web applications. View my projects and experience." />
  <meta property="og:site_name" content="Darshan Gowda G S Portfolio" />
  <meta property="og:locale" content="en_US" />
  <meta property="og:image" content="{site_url}/og-image.avif" />
  <meta property="og:image:width" content="1200" />
  <meta property="og:image:height" content="630" />
  <meta name="twitter:card" content="summary_large_image" />
  <meta name="twitter:title" content="{title}" />
  <meta name="twitter:description" content="Full-Stack Developer &amp; Data Analytics Student. MERN stack expert building scalable web applications." />
  <meta name="twitter:image" content="{site_url}/og-image.avif" />
  <meta name="twitter:creator" content="@DarshanG_S" />
  <style>{fonts_css}</style>
  <link rel="preload" href="/assets/robotoflex-179082b25111.woff2" as="font" type="font/woff2" crossorigin />
  <link rel="dns-prefetch" href="https://github.com" />
  <link rel="dns-prefetch" href="https://www.linkedin.com" />
  <link rel="dns-prefetch" href="https://drive.google.com" />
  <link rel="stylesheet" href="/styles.css" />
  <link rel="modulepreload" href="/pkg/portfolio_wasm.js" />
  <link rel="preload" href="/pkg/portfolio_wasm_bg.wasm" as="fetch" type="application/wasm" crossorigin />
  <script type="application/ld+json">{person_json}</script>
  <script type="application/ld+json">{website_json}</script>
  <script type="application/ld+json">{profile_json}</script>
  <script async src="https://www.googletagmanager.com/gtag/js?id={ga_id}"></script>
  <script>
    window.dataLayer = window.dataLayer || [];
    function gtag(){{dataLayer.push(arguments);}}
    gtag('js', new Date());
    gtag('config', '{ga_id}');
    (function(w,d,s,l,i){{w[l]=w[l]||[];w[l].push({{'gtm.start':new Date().getTime(),event:'gtm.js'}});var f=d.getElementsByTagName(s)[0],j=d.createElement(s),dl=l!='dataLayer'?'&l='+l:'';j.async=true;j.src='https://www.googletagmanager.com/gtm.js?id='+i+dl;f.parentNode.insertBefore(j,f);}})(window,document,'script','dataLayer','{gtm_id}');
  </script>
</head>
<body style="margin:0;padding:0;background:#050505;color:#fff">
  <noscript><div style="padding:2rem;text-align:center;color:white;background:#050505">This website requires JavaScript and WebAssembly. Please enable them to continue.</div></noscript>
  <div class="bg-gradient-to-br from-[#050505] via-[#050505] to-[#050505] text-white min-h-screen overflow-x-hidden relative">
    <a href="#main-content" class="sr-only focus:not-sr-only focus:absolute focus:z-50 focus:p-4 focus:bg-white focus:text-black">Skip to content</a>
    <div class="fixed top-0 inset-x-0 h-50 z-30 pointer-events-none top-shadow-fade"></div>
"##,
        title = escape_html(PAGE_TITLE),
        desc = escape_html(PAGE_DESCRIPTION),
        verif = escape_html(cfg.google_verification),
        site_url = escape_html(cfg.site_url),
        ga_id = escape_html(cfg.ga_id),
        gtm_id = escape_html(cfg.gtm_id),
        fonts_css = crate::assets::FONTS_CSS,
    );

    render_svg_sprite(&mut html);
    render_navbar(&mut html);
    render_hero(&mut html);
    html.push_str(r#"<main id="main-content" class="relative">"#);
    render_about(&mut html);
    render_skills(&mut html);
    render_experience(&mut html);
    render_projects(&mut html);
    render_certifications(&mut html);
    render_contact(&mut html, cfg);
    html.push_str("</main>");

    html.push_str(
        r#"  </div>
  <script type="module">
    import init from '/pkg/portfolio_wasm.js';
    init().catch(err => console.error('WASM init failed:', err));
  </script>
</body>
</html>
"#,
    );
    html
}

fn render_svg_sprite(html: &mut String) {
    html.push_str(r#"<svg style="position:absolute;width:0;height:0;overflow:hidden" aria-hidden="true"><defs>"#);
    for (idx, skill) in SKILLS.iter().enumerate() {
        let (vb, body) = svg_icon_parts(skill.icon);
        let _ = write!(
            html,
            r#"<symbol id="skill-icon-{idx}" viewBox="{vb}">{body}</symbol>"#
        );
    }
    let (gh_vb, gh_body) = svg_icon_parts(portfolio_core::IconKind::Github);
    let _ = write!(
        html,
        r#"<symbol id="icon-github" viewBox="{gh_vb}">{gh_body}</symbol><symbol id="icon-external" viewBox="0 0 24 24">{EXTERNAL_LINK_BODY}</symbol><symbol id="icon-play" viewBox="0 0 24 24">{PLAY_BODY}</symbol></defs></svg>"#
    );
}

const NEON_EDGES: &str = concat!(
    r#"<span class="absolute pointer-events-none h-px opacity-0 group-hover:opacity-100 transition-opacity duration-500 ease-out inset-x-0 top-0 bg-gradient-to-r w-3/4 mx-auto from-transparent via-white to-transparent block"></span>"#,
    r#"<span class="absolute pointer-events-none group-hover:opacity-30 opacity-0 transition-opacity duration-500 ease-out inset-x-0 h-px -bottom-px bg-gradient-to-r w-3/4 mx-auto from-transparent via-white to-transparent block"></span>"#,
);

fn render_navbar(html: &mut String) {
    html.push_str(
        r#"
    <div id="desktop-navbar" class="hidden md:flex fixed top-6 inset-x-0 justify-center z-50 pointer-events-none -translate-y-20 opacity-0 transition-all duration-500 ease-out">
      <nav class="pointer-events-auto rounded-full px-3 py-1.5 duration-300 group overflow-hidden nav-glass-group relative" style="width:fit-content">
        <span class="absolute h-px opacity-100 inset-x-0 top-0 bg-gradient-to-r w-3/4 mx-auto from-transparent via-white/50 to-transparent pointer-events-none"></span>
        <span class="absolute h-px opacity-100 inset-x-0 bottom-0 bg-gradient-to-r w-3/4 mx-auto from-transparent via-white/50 to-transparent pointer-events-none"></span>
        <div class="absolute inset-0 rounded-full overflow-hidden pointer-events-none">
          <div class="absolute inset-0 bg-gradient-to-tr from-white/5 to-transparent opacity-30"></div>
        </div>
        <div class="flex items-center p-1 relative z-10">
          <div id="desktop-nav-bubble" class="nav-bubble-desktop pointer-events-none" style="top:0;left:0;width:0;height:0;opacity:0"></div>
"#,
    );
    for (idx, link) in NAV_LINKS.iter().enumerate() {
        let is_first = idx == 0;
        let active_class = if is_first {
            "text-white"
        } else {
            "text-gray-300 hover:text-white"
        };
        let active_attr = if is_first { "true" } else { "false" };
        let _ = write!(
            html,
            r#"<button type="button" data-nav-target="{link}" data-active="{active_attr}" class="nav-link-btn {active_class}"><span class="relative z-10">{link}</span></button>"#
        );
    }
    html.push_str(
        r#"
        </div>
      </nav>
    </div>

    <div id="mobile-navbar" class="md:hidden fixed top-6 inset-x-0 flex justify-center z-50 pointer-events-none -translate-y-20 opacity-0 transition-all duration-500 ease-out">
      <div id="mobile-nav-shell" class="pointer-events-auto rounded-3xl overflow-hidden nav-mobile-glass nav-mobile-base nav-mobile-closed relative z-50">
        <span class="absolute h-px opacity-100 inset-x-0 top-0 bg-gradient-to-r w-3/4 mx-auto from-transparent via-white/40 to-transparent pointer-events-none"></span>
        <span class="absolute h-px opacity-100 inset-x-0 bottom-0 bg-gradient-to-r w-3/4 mx-auto from-transparent via-white/40 to-transparent pointer-events-none"></span>
        <div class="absolute inset-0 pointer-events-none">
          <div class="absolute inset-0 bg-gradient-to-tr from-white/10 to-transparent opacity-30"></div>
        </div>
        <button id="mobile-nav-toggle" type="button" aria-label="Home navigation menu" aria-expanded="false" class="relative w-full h-[40px] flex items-center justify-center cursor-pointer" style="transition:opacity 0.25s ease-out;background:none;border:none">
          <span id="mobile-active-label" class="text-white text-sm font-medium tracking-wider uppercase drop-shadow-md px-6">Home</span>
        </button>
        <div id="mobile-nav-drawer" inert class="absolute top-0 left-0 w-full opacity-0 pointer-events-none" style="height:284px;transition:opacity 0.3s ease-out">
          <div class="w-full h-full flex flex-col items-center justify-center py-3 space-y-1 relative z-0">
            <div id="mobile-nav-bubble" class="nav-mobile-bubble pointer-events-none" style="top:0;left:10%;width:80%;height:0;opacity:0"></div>
"#,
    );
    for (idx, link) in NAV_LINKS.iter().enumerate() {
        let is_first = idx == 0;
        let active_class = if is_first {
            "text-white"
        } else {
            "text-gray-300 hover:text-white"
        };
        let active_attr = if is_first { "true" } else { "false" };
        let _ = write!(
            html,
            r#"<button type="button" data-nav-target="{link}" data-active="{active_attr}" class="relative w-full py-1 text-base font-medium uppercase tracking-wider transition-colors duration-300 shrink-0 drop-shadow-md {active_class}" style="text-shadow:0 0 10px rgba(255,255,255,0.5),0 0 20px rgba(255,255,255,0.3)"><span class="relative z-10">{link}</span></button>"#
        );
    }
    html.push_str(
        r#"
          </div>
        </div>
      </div>
      <div id="mobile-nav-backdrop" class="hidden fixed inset-0 z-40"></div>
    </div>
"#,
    );
}

fn render_hero(html: &mut String) {
    let arrow_up =
        arrow_up_svg("w-5 h-5 group-hover:-translate-y-1 transition-transform duration-300");
    let arrow_right = arrow_right_svg("w-4 h-4 group-hover:translate-x-1 transition-transform");

    html.push_str(
        r#"
    <button id="scroll-to-top-btn" type="button" aria-label="Scroll to top" class="fixed bottom-8 right-6 z-50 p-3 rounded-full glass-element glass-base text-gray-300 hover:text-white transition-all duration-300 flex items-center justify-center group shadow-[0_8px_20px_rgba(0,0,0,0.6)] opacity-0 pointer-events-none">
"#,
    );
    html.push_str(&arrow_up);
    html.push_str(
        r#"
    </button>
    <section id="home" class="relative h-[100svh] w-full overflow-hidden flex flex-col items-center justify-start bg-black" style="contain:layout paint">
      <div class="absolute inset-0 z-0">
        <div id="light-rays-container" class="w-full h-full pointer-events-none z-[3] overflow-hidden relative custom-rays"></div>
      </div>
      <div class="relative z-10 w-full max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 flex flex-col items-center justify-center h-full gap-4 sm:gap-6 md:gap-8 pt-20 sm:pt-24">
        <div class="w-full max-w-5xl" data-reveal="scale" data-reveal-once="true">
          <div class="relative w-full h-[80px] sm:h-[120px] md:h-[140px] flex items-center justify-center">
            <div id="text-pressure-container" class="relative w-full h-full overflow-hidden bg-transparent">
              <h1 id="text-pressure-title" aria-label="DARSHAN GOWDA G S" class="text-pressure-title flex justify-between uppercase text-center" style="font-family:'Roboto Flex',sans-serif;font-size:48px;line-height:1;margin:0;font-weight:100;color:#FFFFFF">
"#,
    );
    for ch in "DARSHAN GOWDA G S".chars() {
        let display = if ch == ' ' { "&nbsp;" } else { "" };
        if display.is_empty() {
            let _ = write!(
                html,
                r#"<span data-char="{ch}" class="inline-block" style="will-change:font-variation-settings">{ch}</span>"#
            );
        } else {
            let _ = write!(
                html,
                r#"<span data-char=" " class="inline-block" style="will-change:font-variation-settings">&nbsp;</span>"#
            );
        }
    }
    let _ = write!(
        html,
        r#"
              </h1>
            </div>
          </div>
        </div>
        <p data-reveal="up" data-reveal-delay="180" data-reveal-once="true" class="text-center text-gray-300 text-base sm:text-lg md:text-xl max-w-2xl leading-relaxed font-light px-4">
          Software developer &amp; data analytics student crafting responsive web, mobile, and desktop apps. Detailed-oriented team player who lives for clean code and next-gen tech.
        </p>
        <div data-reveal="up" data-reveal-delay="300" data-reveal-once="true" class="flex flex-col sm:flex-row items-center gap-4 w-auto">
          <button type="button" data-scroll-target="projects" data-cta-label="View My Work" aria-label="View My Work" class="relative group border mx-auto text-center rounded-full cursor-pointer inline-flex items-center justify-center transition-all duration-300 ease-out transform active:scale-95 bg-white hover:bg-gray-200 text-black border-transparent hover:border-white/50 px-10 py-3 w-56 sm:w-auto">
            {NEON_EDGES}<span class="flex items-center justify-center gap-2 whitespace-nowrap">View My Work {arrow_right}</span>
          </button>
          <button type="button" data-scroll-target="contact" data-cta-label="Contact Me" aria-label="Contact Me" class="relative group border mx-auto text-center rounded-full cursor-pointer inline-flex items-center justify-center transition-all duration-300 ease-out transform active:scale-95 bg-white/5 hover:bg-white/10 border-white/20 text-white hover:border-white/40 px-10 py-3 w-56 sm:w-auto">
            {NEON_EDGES}Contact Me
          </button>
        </div>
        <div class="flex items-center gap-6 mt-2 sm:mt-4">
"#,
    );
    for (idx, link) in HERO_SOCIAL_LINKS.iter().enumerate() {
        let icon = svg_icon(link.icon, "w-6 h-6 sm:w-7 sm:h-7");
        let target_attr = if link.external {
            r#" target="_blank" rel="noopener noreferrer""#
        } else {
            ""
        };
        let delay = 380 + idx * 80;
        let _ = write!(
            html,
            r#"<a href="{href}"{target_attr} data-reveal="pop" data-reveal-delay="{delay}" data-reveal-once="true" class="p-3 group block" aria-label="{label}"><div class="text-gray-400 group-hover:text-white transition-all duration-300 group-hover:scale-110 transform">{icon}</div></a>"#,
            href = link.href,
            label = link.label
        );
    }
    html.push_str("        </div>\n      </div>\n    </section>\n");
}

fn render_about(html: &mut String) {
    html.push_str(
        r#"
    <section id="about" class="py-24 px-4 sm:px-8 relative overflow-hidden section-lazy">
      <div class="max-w-[1600px] w-full mx-auto">
        <div data-reveal="up" class="text-center mb-16">
          <h2 class="glass-heading text-3xl sm:text-4xl md:text-5xl font-bold mb-6 text-white">
            About <span class="text-gray-400">Me</span>
          </h2>
        </div>
        <div class="relative grid grid-cols-1 lg:grid-cols-3 gap-8 lg:gap-12 items-center">
          <div data-reveal="left" class="lg:col-span-1 flex justify-center items-center w-full mb-20 lg:mb-0">
            <div class="w-full max-w-[220px] sm:max-w-[350px] lg:max-w-none h-[220px] sm:h-[380px] lg:h-[500px] flex items-center justify-center relative mx-auto">
              <div class="absolute inset-0 border border-white/5 rounded-full scale-110 opacity-20 animate-spin-slow pointer-events-none"></div>
              <figure id="tilted-card" class="relative w-full h-full [perspective:800px] flex flex-col items-center justify-center touch-none">
                <div id="tilted-card-inner" class="relative [transform-style:preserve-3d] transition-transform duration-200 ease-out w-[280px] h-[280px] md:w-[400px] md:h-[400px]">
                  <div id="tilted-card-glow" class="absolute inset-0 rounded-full blur-2xl opacity-70 transition-all duration-300 -z-10 will-change-transform" style="background:conic-gradient(from 0deg, transparent, white, transparent 30%);animation:spin-slow 4s linear infinite"></div>
                  <img src="/assets/profile-picture.avif" srcset="/assets/profile-560.avif 560w, /assets/profile-800.avif 800w, /assets/profile-picture.avif 1254w" sizes="(min-width: 768px) 400px, 280px" alt="Darshan Gowda G S" loading="lazy" decoding="async" class="w-full h-full object-cover rounded-full will-change-transform [transform:translateZ(0)]" />
                </div>
              </figure>
            </div>
          </div>
          <div data-reveal="right" data-reveal-delay="100" class="lg:col-span-2 space-y-6 w-full max-w-2xl mx-auto lg:max-w-none">
            <div class="relative bg-white/5 border border-white/15 shadow-xl rounded-[2rem] p-8 sm:p-10 overflow-hidden group hover:border-white/20 transition-colors duration-500">
              <div class="absolute inset-0 bg-gradient-to-br from-white/10 via-transparent to-transparent opacity-30 pointer-events-none"></div>
              <div class="relative z-10 space-y-6 text-gray-300 leading-relaxed text-base sm:text-lg text-justify">
                <div>
                  <h3 class="text-white text-xl font-semibold mb-3 flex items-center gap-2">
                    <span class="w-8 h-[2px] bg-white/50 rounded-full"></span>
                    Who I Am
                  </h3>
                  <p>
                    I'm a <strong class="text-white font-semibold">Full-Stack Developer</strong> and <strong class="text-white font-semibold">Data Enthusiast</strong> currently pursuing an <strong class="text-gray-100">MSc in Data Analytics</strong> at Christ University, Bengaluru, after completing a BCA from St. Joseph's University, Bengaluru. With experience as a <strong class="text-white">Software Development Intern</strong> at WspacesAI Labs, the focus has been on improving system efficiency, enhancing user experience, and delivering features on time in a collaborative, fast-paced environment.
                  </p>
                </div>
                <div>
                  <h3 class="text-white text-xl font-semibold mb-3 flex items-center gap-2">
                    <span class="w-8 h-[2px] bg-white/50 rounded-full"></span>
                    What I Do
                  </h3>
                  <p class="mb-4">
                    I work primarily with the <strong class="text-white font-semibold">MERN stack</strong> and have built production-ready projects. I'm skilled in <strong class="text-white">Python libraries for Data Science, AI &amp; ML</strong>, and develop <strong class="text-gray-100">mobile apps using Android Studio &amp; React Native</strong>. My expertise includes <strong class="text-white">PowerBI and Python visualization</strong> for creating compelling data insights.
                  </p>
                  <p>
                    Proficient in MySQL, AWS, Docker, and mobile development, with a strong focus on performance optimization—cutting API calls by 60% and slashing report generation time by 65%. Outside coding, published research on deep learning frontiers, hold AWS Academy certifications (Cloud Foundations), and actively mentor junior students in web development concepts and open-source contributions.
                  </p>
                </div>
              </div>
            </div>
          </div>
        </div>
      </div>
    </section>
"#,
    );
}

fn render_skills(html: &mut String) {
    html.push_str(
        r#"
    <section id="skills" class="py-24 relative overflow-hidden section-lazy">
      <div class="max-w-7xl mx-auto mb-16 relative z-10 px-6">
        <div data-reveal="up" class="text-center">
          <h2 class="glass-heading text-5xl md:text-7xl font-bold text-white mb-6 font-heading tracking-tight">Skills</h2>
        </div>
      </div>
      <div data-reveal="right-wide" class="w-full relative">
        <div class="absolute left-0 top-0 bottom-0 w-24 md:w-48 bg-gradient-to-r from-[#050505] to-transparent z-10 pointer-events-none"></div>
        <div class="absolute right-0 top-0 bottom-0 w-24 md:w-48 bg-gradient-to-l from-[#050505] to-transparent z-10 pointer-events-none"></div>
        <div id="logo-loop-container" class="relative group overflow-x-hidden select-none touch-none" style="width:100%;cursor:grab;--logoloop-gap:40px;--logoloop-logoHeight:140px" role="region" aria-label="Technical skills">
          <div id="logo-loop-track" class="flex will-change-transform select-none relative z-0 flex-row w-max">
"#,
    );
    for copy_idx in 0..3 {
        let id_attr = if copy_idx == 0 {
            r#" id="logo-loop-seq-0""#
        } else {
            ""
        };
        let aria_hidden = if copy_idx > 0 { "true" } else { "false" };
        let tab_index = if copy_idx > 0 { " tabindex=\"-1\"" } else { "" };
        let _ = write!(
            html,
            r#"<ul{id_attr} class="flex items-center" role="list" aria-hidden="{aria_hidden}">"#
        );
        for (idx, skill) in SKILLS.iter().enumerate() {
            let svg = svg_use(&format!("skill-icon-{idx}"), "w-12 h-12 md:w-14 md:h-14");
            let _ = write!(
                html,
                r#"<li class="flex-none mr-[40px]" role="listitem">
                  <a href="{href}"{tab_index} target="_blank" rel="noopener noreferrer" class="flex flex-col items-center justify-center gap-4 group/skill p-4 no-underline" aria-label="Learn more about {title}">
                    <div class="w-24 h-24 md:w-32 md:h-32 rounded-3xl flex items-center justify-center transition-all duration-300 bg-white/5 border border-white/10 group-hover/skill:border-white/40 group-hover/skill:bg-white/10">
                      <div class="text-gray-400 group-hover/skill:text-white transition-colors duration-300">{svg}</div>
                    </div>
                    <span class="text-sm md:text-base font-medium uppercase tracking-widest transition-colors duration-300 text-gray-500 group-hover/skill:text-white">{title}</span>
                  </a>
                </li>"#,
                href = skill.href,
                title = escape_html(skill.title)
            );
        }
        html.push_str("</ul>");
    }
    html.push_str("          </div>\n        </div>\n      </div>\n    </section>\n");
}

fn render_experience(html: &mut String) {
    html.push_str(
        r#"
    <section id="experience" class="py-24 relative overflow-hidden section-lazy">
      <div class="max-w-7xl mx-auto px-6 relative z-10">
        <div data-reveal="up" class="text-center mb-16">
          <h2 class="glass-heading text-5xl md:text-7xl font-bold font-heading mb-6 tracking-tight text-white">Experience</h2>
        </div>
        <div class="absolute left-6 md:left-1/2 top-[200px] bottom-24 w-px bg-white/5 md:-translate-x-1/2"></div>
        <div id="experience-timeline-spine" class="absolute left-6 md:left-1/2 top-[200px] bottom-24 w-px bg-gradient-to-b from-white via-white/50 to-transparent md:-translate-x-1/2" style="transform-origin:top center;transform:scaleY(0);will-change:transform;transition:transform 160ms cubic-bezier(0.22,1,0.36,1)"></div>
        <div class="space-y-12">
"#,
    );
    for (index, item) in TIMELINE_ITEMS.iter().enumerate() {
        let is_even = index % 2 == 0;
        let row_dir = if is_even { "md:flex-row-reverse" } else { "" };
        let content_dir = if is_even { "left" } else { "right" };
        let side_pad = if is_even {
            "md:pr-16 md:text-right"
        } else {
            "md:pl-16 md:text-left"
        };
        let marker_svg = svg_icon(item.icon, "w-5 h-5 md:w-6 md:h-6 text-white");
        let cert_html = match item.certificate_link {
            Some(link) => format!(
                r#"<a href="{link}" target="_blank" rel="noopener noreferrer" class="text-xs text-gray-400 hover:text-white transition-colors underline underline-offset-4" aria-label="View certificate for {title} at {org}">View Certificate</a>"#,
                title = escape_html(item.title),
                org = escape_html(item.organization)
            ),
            None => String::new(),
        };

        let _ = write!(
            html,
            r#"
          <div class="timeline-item relative flex flex-col md:flex-row gap-8 md:gap-0 {row_dir}">
            <div class="hidden md:block md:w-1/2"></div>
            <div class="left-6 absolute -translate-x-1/2 md:left-1/2 md:-translate-x-1/2 flex justify-center">
              <div data-reveal="pop" data-reveal-delay="140" class="w-12 h-12 md:w-16 md:h-16 rounded-full bg-black border border-white/20 flex items-center justify-center z-20 relative shadow-[0_0_20px_rgba(255,255,255,0.15)]">
                {marker_svg}
              </div>
            </div>
            <div class="pl-14 md:pl-0 w-full md:w-1/2 {side_pad}">
              <div data-reveal="{content_dir}" class="glass-panel relative p-6 md:p-8 rounded-3xl overflow-hidden group border border-white/10 hover:border-white/20 transition-colors duration-300">
                <div class="absolute inset-0 bg-gradient-to-br from-white/5 to-transparent pointer-events-none"></div>
                <div class="flex flex-col gap-4 relative z-10">
                  <div class="flex flex-col md:flex-row md:items-center justify-between gap-2">
                    <span class="inline-block px-3 py-1 text-xs font-bold tracking-wider text-white uppercase border border-white/20 rounded-full bg-white/5 w-fit">{period}</span>
                    {cert_html}
                  </div>
                  <div>
                    <h3 class="text-xl md:text-2xl font-bold text-white mb-1 font-heading">{title}</h3>
                    <p class="text-base md:text-lg text-gray-400 font-light">{org}</p>
                  </div>
                  <p class="text-gray-400 leading-relaxed text-sm md:text-base border-t border-white/5 pt-4">{desc}</p>
                </div>
              </div>
            </div>
          </div>
"#,
            period = escape_html(item.period),
            title = escape_html(item.title),
            org = escape_html(item.organization),
            desc = escape_html(item.description),
        );
    }
    html.push_str("        </div>\n      </div>\n    </section>\n");
}

fn render_projects(html: &mut String) {
    let github_svg = svg_use("icon-github", "w-[18px] h-[18px]");
    let ext_svg = svg_use("icon-external", "w-5 h-5");
    let play_icon = svg_use("icon-play", "w-[18px] h-[18px]");

    html.push_str(
        r#"
    <section id="projects" class="py-24 relative overflow-hidden">
      <div class="max-w-7xl mx-auto px-6 relative z-10">
        <div data-reveal="up" class="text-center mb-16">
          <h2 class="glass-heading text-5xl md:text-7xl font-bold text-white mb-6 font-heading tracking-tight">Projects</h2>
        </div>
        <div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-8 lg:gap-10">
"#,
    );

    for (index, project) in PROJECTS.iter().enumerate() {
        let proj_col = index % 3;
        let is_odd = if index % 2 == 1 { "true" } else { "false" };
        let reveal_delay = proj_col * 80;
        let vignette = if project.is_vignette {
            "shadow-[inset_0_0_30px_rgba(0,0,0,0.8)]"
        } else {
            ""
        };
        let action_url = project.live_link.or(project.demo_video);
        let is_live = project.live_link.is_some();
        let action_label = if is_live { "Live Demo" } else { "Demo Video" };
        let action_short = if is_live { "Live" } else { "Demo" };
        let action_svg = if is_live { &ext_svg } else { &play_icon };

        let mut desktop_actions = String::new();
        let mut mobile_actions = String::new();

        if let Some(gh) = project.github_link {
            let _ = write!(
                desktop_actions,
                r#"<a href="{gh}" target="_blank" rel="noopener noreferrer" class="p-3 rounded-full bg-white/10 text-white border border-white/20 backdrop-blur-md transition-all duration-300 hover:bg-white hover:text-black hover:scale-105 active:scale-95 cursor-pointer" title="Code" aria-label="Code for {t}">{github_svg}</a>"#,
                t = escape_html(project.title)
            );
            let _ = write!(
                mobile_actions,
                r#"<a href="{gh}" target="_blank" rel="noopener noreferrer" class="flex items-center gap-2 px-4 py-2 rounded-full text-sm font-medium border border-white/20 transition-all active:scale-95 bg-white/10 text-white backdrop-blur-md" aria-label="Code for {t}">{github_svg}<span>Code</span></a>"#,
                t = escape_html(project.title)
            );
        }

        if let Some(url) = action_url {
            let _ = write!(
                desktop_actions,
                r#"<a href="{url}" target="_blank" rel="noopener noreferrer" class="p-3 rounded-full bg-white/10 text-white border border-white/20 backdrop-blur-md transition-all duration-300 hover:bg-white hover:text-black hover:scale-105 active:scale-95 cursor-pointer" title="{action_label}" aria-label="{action_label} for {t}">{action_svg}</a>"#,
                t = escape_html(project.title)
            );
            let _ = write!(
                mobile_actions,
                r#"<a href="{url}" target="_blank" rel="noopener noreferrer" class="flex items-center gap-2 px-4 py-2 rounded-full text-sm font-medium border border-white/20 transition-all active:scale-95 bg-white/90 text-black" aria-label="{action_label} for {t}">{action_svg}<span>{action_short}</span></a>"#,
                t = escape_html(project.title)
            );
        }

        let mut tags_html = String::new();
        for tag in project.tags {
            let _ = write!(
                tags_html,
                r#"<span class="glass-element text-[10px] uppercase tracking-wider font-bold px-3 py-1 rounded-full text-gray-300 cursor-pointer hover:text-white hover:border-white/30 transition-colors">{tag}</span>"#,
                tag = escape_html(tag)
            );
        }

        let _ = write!(
            html,
            r#"
          <div data-reveal="proj-{proj_col}" data-odd="{is_odd}" data-reveal-delay="{reveal_delay}" class="group relative h-full flex flex-col">
            <div class="relative h-full bg-white/5 border border-white/15 rounded-3xl overflow-hidden shadow-lg transition-[box-shadow,border-color] duration-500 hover:shadow-xl hover:border-white/30 flex flex-col">
              <div class="relative aspect-video overflow-hidden">
                <div class="absolute inset-0 z-10 pointer-events-none transition-all duration-500 {vignette}"></div>
                <div class="absolute inset-0 bg-black/20 group-hover:bg-transparent transition-colors duration-500 z-10"></div>
                <img src="{img}" alt="{title}" loading="lazy" decoding="async" class="w-full h-full object-cover transition-transform duration-700" />
                <div class="absolute inset-0 z-20 opacity-0 group-hover:opacity-100 transition-opacity duration-300 hidden md:flex items-center justify-center gap-4 bg-black/60 backdrop-blur-[2px]">
                  {desktop_actions}
                </div>
                <div class="absolute bottom-0 left-0 right-0 z-20 md:hidden flex items-center justify-center gap-3 p-4 pt-12 bg-gradient-to-t from-black via-black/70 to-transparent">
                  {mobile_actions}
                </div>
              </div>
              <div class="p-6 md:p-8 flex flex-col flex-grow">
                <div class="flex flex-wrap gap-2 mb-4">{tags_html}</div>
                <h3 class="text-2xl font-bold text-white mb-3 font-heading leading-tight group-hover:text-gray-200 transition-colors">{title}</h3>
                <p class="text-gray-400 text-sm leading-relaxed flex-grow">{desc}</p>
              </div>
              <div class="absolute bottom-0 left-0 w-full h-[2px] bg-gradient-to-r from-transparent via-white/20 to-transparent opacity-0 group-hover:opacity-100 transition-opacity duration-500"></div>
            </div>
          </div>
"#,
            img = project.image_path,
            title = escape_html(project.title),
            desc = escape_html(project.description),
        );
    }

    html.push_str("        </div>\n      </div>\n    </section>\n");
}

fn render_certifications(html: &mut String) {
    html.push_str(
        r#"
    <section id="certifications" class="py-24 relative overflow-hidden section-lazy">
      <div class="max-w-7xl mx-auto px-6 relative z-10">
        <div data-reveal="up" class="cert-header flex flex-col items-center text-center mb-16">
          <h2 class="glass-heading text-5xl md:text-7xl font-bold text-white mb-6 font-heading tracking-tight">Certifications</h2>
        </div>
        <div class="cert-grid grid grid-cols-1 md:grid-cols-2 gap-6 md:gap-8 max-w-4xl mx-auto">
"#,
    );
    for (idx, cert) in CERTIFICATIONS.iter().enumerate() {
        let icon = svg_icon(cert.icon, "w-6 h-6");
        let dir = if idx % 2 == 0 { "left" } else { "right" };
        let delay = idx * 80;
        let _ = write!(
            html,
            r#"
          <div data-reveal="{dir}" data-reveal-delay="{delay}" class="cert-card group relative h-full">
            <div class="h-full p-6 md:p-8 rounded-3xl bg-white/5 border border-white/15 shadow-lg transition-all duration-300 hover:border-white/30 hover:shadow-xl flex flex-col">
              <div class="flex items-start justify-between gap-4 mb-6">
                <div class="w-12 h-12 rounded-xl bg-white/5 flex items-center justify-center border border-white/10 text-2xl text-gray-300 group-hover:text-white group-hover:bg-white/10 transition-colors">{icon}</div>
                <span class="text-xs font-bold tracking-widest text-gray-500 uppercase border border-white/10 px-3 py-1 rounded-full bg-black/20">{issuer}</span>
              </div>
              <h3 class="text-xl font-bold text-white mb-3 font-heading group-hover:text-gray-200 transition-colors">{title}</h3>
              <p class="text-gray-400 text-sm leading-relaxed mb-6 flex-grow">{desc}</p>
              <a href="{link}" target="_blank" rel="noopener noreferrer" aria-label="View certification for {title}" class="relative group border mx-auto text-center rounded-full cursor-pointer inline-flex items-center justify-center transition-all duration-300 ease-out transform active:scale-95 bg-white/5 hover:bg-white/10 border-white/20 text-white hover:border-white/40 px-7 py-2 w-full">{NEON_EDGES}View Certificate</a>
            </div>
          </div>
"#,
            issuer = escape_html(cert.issuer),
            title = escape_html(cert.title),
            desc = escape_html(cert.description),
            link = cert.link,
        );
    }
    html.push_str("        </div>\n      </div>\n    </section>\n");
}

fn render_contact(html: &mut String, cfg: &RenderConfig<'_>) {
    let send_svg = paper_plane_svg("w-4 h-4");
    let ejs_service = escape_html(cfg.emailjs_service_id.unwrap_or(""));
    let ejs_template = escape_html(cfg.emailjs_template_id.unwrap_or(""));
    let ejs_key = escape_html(cfg.emailjs_public_key.unwrap_or(""));
    html.push_str(
        r#"
    <section id="contact" class="py-24 relative overflow-hidden section-lazy">
      <div class="fixed top-24 left-1/2 -translate-x-1/2 z-[100] w-full max-w-sm px-4 pointer-events-none">
        <div id="contact-toast" role="status" aria-live="polite" class="pointer-events-none flex items-center gap-3 p-4 rounded-xl border backdrop-blur-xl shadow-2xl opacity-0 -translate-y-4 transition-all duration-300">
          <span id="contact-toast-message" class="font-medium text-sm"></span>
        </div>
      </div>
      <div class="max-w-7xl mx-auto px-6 relative z-10">
        <div data-reveal="up" class="contact-header text-center mb-16">
          <h2 class="glass-heading text-4xl md:text-7xl font-bold text-white mb-6 font-heading tracking-tight">Contact Me</h2>
        </div>
        <div class="contact-content grid md:grid-cols-2 gap-10 md:gap-24 items-start">
          <div data-reveal="left" class="contact-left">
            <h3 class="text-2xl md:text-3xl font-bold text-white mb-6 font-heading">Let's collaborate</h3>
            <p class="text-gray-400 leading-relaxed mb-12 text-base md:text-lg">
              I'm currently looking for new opportunities. Whether you have a question or just want to say hi, I'll try my best to get back to you!
            </p>
            <div class="space-y-8 mb-12">
"#,
    );

    for detail in CONTACT_DETAILS {
        let icon = svg_icon(detail.icon, "w-5 h-5");
        let val_html = match detail.href {
            Some(href) => format!(
                r#"<a href="{href}" class="text-lg md:text-xl text-white hover:text-gray-300 transition-colors font-medium break-all">{v}</a>"#,
                v = escape_html(detail.value)
            ),
            None => format!(
                r#"<span class="text-lg md:text-xl text-white font-medium">{v}</span>"#,
                v = escape_html(detail.value)
            ),
        };
        let _ = write!(
            html,
            r#"
              <div class="flex items-center gap-6">
                <div class="w-14 h-14 rounded-full bg-white/5 border border-white/10 flex items-center justify-center text-xl text-gray-300">{icon}</div>
                <div>
                  <span class="block text-xs font-bold uppercase tracking-wider text-gray-500 mb-1">{label}</span>
                  {val_html}
                </div>
              </div>
"#,
            label = escape_html(detail.label)
        );
    }

    html.push_str(
        r#"
            </div>
            <div class="border-t border-white/10 pt-10">
              <h4 class="text-sm font-bold uppercase tracking-wider text-gray-500 mb-6">Socials</h4>
              <div class="flex gap-4">
"#,
    );
    for link in CONTACT_SOCIAL_LINKS {
        let icon = svg_icon(link.icon, "w-5 h-5");
        let _ = write!(
            html,
            r#"<a href="{href}" target="_blank" rel="noopener noreferrer" class="w-12 h-12 rounded-full bg-white/5 border border-white/10 flex items-center justify-center text-gray-300 hover:text-black hover:bg-white hover:border-white transition-all duration-300" aria-label="Visit my {label} profile">{icon}</a>"#,
            href = link.href,
            label = link.label
        );
    }
    let _ = write!(
        html,
        r#"
              </div>
            </div>
          </div>
          <div data-reveal="right" class="contact-right bg-white/5 border border-white/15 rounded-3xl p-6 md:p-10 shadow-xl">
            <form id="contact-form" data-emailjs-service="{ejs_service}" data-emailjs-template="{ejs_template}" data-emailjs-key="{ejs_key}" novalidate>
              <div class="grid grid-cols-1 md:grid-cols-2 gap-6">
                <div class="mb-6">
                  <label for="name" class="block text-xs font-bold uppercase tracking-wider text-gray-400 mb-2">Name <span class="text-gray-300">*</span></label>
                  <input id="name" type="text" name="name" class="w-full bg-white/5 border border-white/10 rounded-xl p-4 text-white placeholder-gray-500 focus:outline-none focus:border-white/30 focus:bg-white/10 transition-all" />
                </div>
                <div class="mb-6">
                  <label for="email" class="block text-xs font-bold uppercase tracking-wider text-gray-400 mb-2">Email <span class="text-gray-300">*</span></label>
                  <input id="email" type="email" name="email" class="w-full bg-white/5 border border-white/10 rounded-xl p-4 text-white placeholder-gray-500 focus:outline-none focus:border-white/30 focus:bg-white/10 transition-all" />
                </div>
              </div>
              <div class="mb-6">
                <label for="subject" class="block text-xs font-bold uppercase tracking-wider text-gray-400 mb-2">Subject <span class="text-gray-300">*</span></label>
                <input id="subject" type="text" name="subject" class="w-full bg-white/5 border border-white/10 rounded-xl p-4 text-white placeholder-gray-500 focus:outline-none focus:border-white/30 focus:bg-white/10 transition-all" />
              </div>
              <div class="mb-6">
                <label for="message" class="block text-xs font-bold uppercase tracking-wider text-gray-400 mb-2">Message <span class="text-gray-300">*</span></label>
                <textarea id="message" name="message" rows="4" class="w-full bg-white/5 border border-white/10 rounded-xl p-4 text-white placeholder-gray-500 focus:outline-none focus:border-white/30 focus:bg-white/10 transition-all resize-none"></textarea>
              </div>
              <button id="contact-submit-btn" type="submit" class="relative group border mx-auto text-center rounded-full cursor-pointer inline-flex items-center justify-center transition-all duration-300 ease-out transform active:scale-95 bg-white hover:bg-gray-200 text-black border-transparent hover:border-white/50 px-7 py-2 w-full mt-4 gap-3">
                {NEON_EDGES}<span id="contact-submit-label">Send Message</span>
                "#,
    );
    html.push_str(&send_svg);
    html.push_str(
        r#"
              </button>
            </form>
          </div>
        </div>
      </div>
    </section>
"#,
    );
}
