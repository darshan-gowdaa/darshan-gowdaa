use serde_json::{json, Value};

pub const SECURITY_HEADERS: &[(&str, &str)] = &[
    ("x-dns-prefetch-control", "on"),
    (
        "strict-transport-security",
        "max-age=63072000; includeSubDomains; preload",
    ),
    ("x-frame-options", "SAMEORIGIN"),
    ("x-content-type-options", "nosniff"),
    ("referrer-policy", "strict-origin-when-cross-origin"),
    (
        "permissions-policy",
        "camera=(), microphone=(), geolocation=(), browsing-topics=()",
    ),
];

pub fn person_schema(site_url: &str) -> Value {
    json!({
        "@context": "https://schema.org",
        "@type": "Person",
        "name": "Darshan Gowda G S",
        "alternateName": [
            "Darshan Gowda",
            "Darshan Gowdaa",
            "Darshan G S",
            "DarshanGS"
        ],
        "url": site_url,
        "image": format!("{site_url}/profile-picture.avif"),
        "jobTitle": ["Full-Stack Developer", "Data Analytics Specialist", "Software Engineer"],
        "worksFor": {
            "@type": "Organization",
            "name": "Freelance / Open to Opportunities"
        },
        "alumniOf": [
            {
                "@type": "CollegeOrUniversity",
                "name": "Christ University",
                "department": "Data Analytics"
            },
            {
                "@type": "CollegeOrUniversity",
                "name": "St. Joseph's University",
                "department": "Computer Applications"
            }
        ],
        "knowsAbout": [
            "MERN Stack",
            "React",
            "Next.js",
            "Node.js",
            "MongoDB",
            "Python",
            "Data Analytics",
            "Machine Learning",
            "Web Development",
            "AI Agents"
        ],
        "sameAs": [
            "https://github.com/darshan-gowdaa",
            "https://www.linkedin.com/in/Darshan-Gowda-G-S",
            "https://x.com/DarshanG_S"
        ],
        "email": "mailto:darshangowdaa223@gmail.com",
        "address": {
            "@type": "PostalAddress",
            "addressLocality": "Bengaluru",
            "addressRegion": "Karnataka",
            "addressCountry": "IN"
        }
    })
}

pub fn website_schema(site_url: &str) -> Value {
    json!({
        "@context": "https://schema.org",
        "@type": "WebSite",
        "name": "Darshan Gowda G S Portfolio",
        "alternateName": "Darshan Gowda - Full Stack Developer",
        "url": site_url,
        "description": "Portfolio website of Darshan Gowda G S, Full-Stack Developer and Data Analytics student",
        "author": {
            "@type": "Person",
            "name": "Darshan Gowda G S"
        }
    })
}

pub fn profile_schema(site_url: &str, date_modified_iso: &str) -> Value {
    json!({
        "@context": "https://schema.org",
        "@type": "ProfilePage",
        "dateCreated": "2023-01-01T00:00:00+00:00",
        "dateModified": date_modified_iso,
        "mainEntity": person_schema(site_url)
    })
}

pub fn robots_txt(site_url: &str) -> String {
    let base = site_url.trim_end_matches('/');
    format!("User-Agent: *\nAllow: /\n\nSitemap: {base}/sitemap.xml\n")
}

pub fn sitemap_xml(site_url: &str, last_modified_iso: &str) -> String {
    let base = site_url.trim_end_matches('/');
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n\
           <url>\n\
             <loc>{base}</loc>\n\
             <lastmod>{last_modified_iso}</lastmod>\n\
             <changefreq>monthly</changefreq>\n\
             <priority>1</priority>\n\
           </url>\n\
         </urlset>\n"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::DEFAULT_SITE_URL;

    #[test]
    fn generates_valid_schemas_and_crawl_files() {
        let p = person_schema(DEFAULT_SITE_URL);
        assert_eq!(p["name"], "Darshan Gowda G S");
        let prof = profile_schema(DEFAULT_SITE_URL, "2026-11-27T00:00:00Z");
        assert_eq!(prof["@type"], "ProfilePage");

        let robots = robots_txt(DEFAULT_SITE_URL);
        assert!(robots.contains("Allow: /"));
        assert!(robots.contains("Sitemap: https://www.darshan-gowdaa.tech/sitemap.xml"));

        let sitemap = sitemap_xml(DEFAULT_SITE_URL, "2026-11-27T00:00:00Z");
        assert!(sitemap.contains("<loc>https://www.darshan-gowdaa.tech</loc>"));
        assert_eq!(SECURITY_HEADERS.len(), 6);
    }
}
