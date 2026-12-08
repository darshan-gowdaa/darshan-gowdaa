use portfolio_core::{CERTIFICATIONS, PROJECTS, SKILLS, TIMELINE_ITEMS};

fn main() {
    let content = serde_json::json!({
        "projects": PROJECTS,
        "skills": SKILLS,
        "timeline": TIMELINE_ITEMS,
        "certifications": CERTIFICATIONS,
    });
    println!("{}", serde_json::to_string_pretty(&content).unwrap());
}
