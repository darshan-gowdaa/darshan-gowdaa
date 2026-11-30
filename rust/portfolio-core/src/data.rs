use serde::Serialize;

pub const DEFAULT_SITE_URL: &str = "https://www.darshan-gowdaa.tech";
pub const DEFAULT_GTM_ID: &str = "GTM-W559HPFT";
pub const DEFAULT_GA_ID: &str = "G-Z2JKPFTP1J";
pub const DEFAULT_GOOGLE_VERIFICATION: &str = "dIZh1upRiawrg8eZU129528sFKJXoVk-cAotMZGUOeI";

pub const PAGE_TITLE: &str = "Darshan Gowda G S | Full-Stack Developer & Data Analytics Portfolio";
pub const PAGE_DESCRIPTION: &str = "Darshan Gowda G S - Full-Stack Developer & Data Analytics Student at Christ University. MERN stack expert building scalable web applications and AI agents. View projects, skills, and experience.";

pub const NAV_LINKS: &[&str] = &[
    "Home",
    "About",
    "Skills",
    "Experience",
    "Projects",
    "Certifications",
    "Contact",
];

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
pub enum IconKind {
    Github,
    Linkedin,
    Envelope,
    GraduationCap,
    Briefcase,
    MapMarker,
    Aws,
    Infosys,
    NextJs,
    React,
    JavaScript,
    NodeJs,
    ExpressJs,
    TailwindCss,
    Python,
    MongoDb,
    MySql,
    PostgreSql,
    Docker,
    Vercel,
    Git,
    PowerBi,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
pub struct SocialLink {
    pub label: &'static str,
    pub href: &'static str,
    pub external: bool,
    pub icon: IconKind,
}

pub const HERO_SOCIAL_LINKS: &[SocialLink] = &[
    SocialLink {
        label: "GitHub",
        href: "https://github.com/darshan-gowdaa",
        external: true,
        icon: IconKind::Github,
    },
    SocialLink {
        label: "LinkedIn",
        href: "https://www.linkedin.com/in/Darshan-Gowda-G-S",
        external: true,
        icon: IconKind::Linkedin,
    },
    SocialLink {
        label: "Email",
        href: "mailto:darshangowdaa223@gmail.com",
        external: false,
        icon: IconKind::Envelope,
    },
];

pub const CONTACT_SOCIAL_LINKS: &[SocialLink] = &[
    SocialLink {
        label: "GitHub",
        href: "https://github.com/darshan-gowdaa",
        external: true,
        icon: IconKind::Github,
    },
    SocialLink {
        label: "LinkedIn",
        href: "https://www.linkedin.com/in/Darshan-Gowda-G-S",
        external: true,
        icon: IconKind::Linkedin,
    },
];

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
pub struct SkillItem {
    pub title: &'static str,
    pub href: &'static str,
    pub icon: IconKind,
}

pub const SKILLS: &[SkillItem] = &[
    SkillItem {
        title: "Next.js",
        href: "https://nextjs.org",
        icon: IconKind::NextJs,
    },
    SkillItem {
        title: "React",
        href: "https://react.dev",
        icon: IconKind::React,
    },
    SkillItem {
        title: "JavaScript",
        href: "https://developer.mozilla.org/en-US/docs/Web/JavaScript",
        icon: IconKind::JavaScript,
    },
    SkillItem {
        title: "Node.js",
        href: "https://nodejs.org",
        icon: IconKind::NodeJs,
    },
    SkillItem {
        title: "Express.js",
        href: "https://expressjs.com",
        icon: IconKind::ExpressJs,
    },
    SkillItem {
        title: "Tailwind CSS",
        href: "https://tailwindcss.com",
        icon: IconKind::TailwindCss,
    },
    SkillItem {
        title: "Python",
        href: "https://www.python.org",
        icon: IconKind::Python,
    },
    SkillItem {
        title: "MongoDB",
        href: "https://www.mongodb.com",
        icon: IconKind::MongoDb,
    },
    SkillItem {
        title: "MySQL",
        href: "https://www.mysql.com",
        icon: IconKind::MySql,
    },
    SkillItem {
        title: "PostgreSQL",
        href: "https://www.postgresql.org",
        icon: IconKind::PostgreSql,
    },
    SkillItem {
        title: "Docker",
        href: "https://www.docker.com",
        icon: IconKind::Docker,
    },
    SkillItem {
        title: "AWS",
        href: "https://aws.amazon.com",
        icon: IconKind::Aws,
    },
    SkillItem {
        title: "Vercel",
        href: "https://vercel.com",
        icon: IconKind::Vercel,
    },
    SkillItem {
        title: "Git/GitHub",
        href: "https://git-scm.com",
        icon: IconKind::Git,
    },
    SkillItem {
        title: "Power BI",
        href: "https://powerbi.microsoft.com",
        icon: IconKind::PowerBi,
    },
];

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
pub struct ExperienceItem {
    pub icon: IconKind,
    pub title: &'static str,
    pub period: &'static str,
    pub organization: &'static str,
    pub description: &'static str,
    pub certificate_link: Option<&'static str>,
}

pub const TIMELINE_ITEMS: &[ExperienceItem] = &[
    ExperienceItem {
        icon: IconKind::GraduationCap,
        title: "Bachelor of Computer Applications",
        period: "2022 - 2025",
        organization: "St. Joseph's University, Bengaluru",
        description: "Building a robust foundation in computer science, focusing on web technologies, database management, and software engineering principles.",
        certificate_link: None,
    },
    ExperienceItem {
        icon: IconKind::Briefcase,
        title: "Software Development Intern",
        period: "Jan 2025 - May 2025",
        organization: "WspacesAI Labs Private Limited",
        description: "Spearheaded frontend development using React and Vite. Optimized CRM workflows, achieving a 30% increase in operational efficiency.",
        certificate_link: Some("https://drive.google.com/file/d/1zN0Dpgxt9sQVyzFuG2YFxRMBQlzm-60c/view?usp=sharing"),
    },
    ExperienceItem {
        icon: IconKind::GraduationCap,
        title: "MSc in Data Analytics",
        period: "2025 - 2027",
        organization: "Christ University, Bengaluru",
        description: "Specializing in advanced data analytics, machine learning algorithms, and big data technologies to drive data-informed decision making.",
        certificate_link: None,
    },
];

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
pub struct ProjectItem {
    pub title: &'static str,
    pub description: &'static str,
    pub tags: &'static [&'static str],
    pub image_path: &'static str,
    pub github_link: Option<&'static str>,
    pub live_link: Option<&'static str>,
    pub demo_video: Option<&'static str>,
    pub is_vignette: bool,
}

pub const PROJECTS: &[ProjectItem] = &[
    ProjectItem {
        title: "MeetMaxxing",
        description: "Multi-agent AI meeting copilot that turns online meetings into structured notes and live action items using modular AI agents and semantic memory.",
        tags: &["React", "Next.js", "Python", "FastAPI", "AI Agents"],
        image_path: "/assets/MeetMaxxing-thumbnail.avif",
        github_link: Some("https://github.com/darshan-gowdaa/MeetMaxxing"),
        live_link: Some("https://meetmaxxing.vercel.app/about"),
        demo_video: None,
        is_vignette: false,
    },
    ProjectItem {
        title: "Speechifier",
        description: "Privacy-first browser text-to-speech app that reads PDF, DOCX, and plain-text files locally using the Web Speech API and Web Workers.",
        tags: &["Web Speech API", "Text-to-Speech", "Privacy"],
        image_path: "/assets/speechifier-thumbnail.avif",
        github_link: Some("https://github.com/darshan-gowdaa/Speechifier"),
        live_link: Some("https://speech-to-text-next.vercel.app/"),
        demo_video: None,
        is_vignette: false,
    },
    ProjectItem {
        title: "Stress-Lens",
        description: "Anonymous student stress intelligence and workload feedback platform built for early detection of student overload and campus burnout trends.",
        tags: &["Python", "FastAPI", "Next.js", "Machine Learning"],
        image_path: "/assets/login-dashboard-thumbnail.avif",
        github_link: Some("https://github.com/darshan-gowdaa/Stress-Lens"),
        live_link: None,
        demo_video: None,
        is_vignette: false,
    },
    ProjectItem {
        title: "Petrol Bunk Management System",
        description: "MERN-stack operations portal for managing fuel inventory tracking, daily sales reports, and staff records with real-time charts.",
        tags: &["MERN Stack", "Dashboard", "Analytics"],
        image_path: "/assets/petrol-bunk-management-thumbnail.avif",
        github_link: Some("https://github.com/darshan-gowdaa/petrol-bunk-management-system"),
        live_link: Some("https://petrol-bunk-management-system-alpha.vercel.app/"),
        demo_video: None,
        is_vignette: false,
    },
    ProjectItem {
        title: "Axiom Pulse Clone",
        description: "Responsive token-discovery UI recreation built with Next.js 16, TypeScript, Redux Toolkit, and Tailwind CSS with simulated real-time pricing.",
        tags: &["Next.js 16", "TypeScript", "Redux Toolkit"],
        image_path: "/assets/axiom-pulse-clone-thumbnail.avif",
        github_link: Some("https://github.com/darshan-gowdaa/axiom-trade-pulse-clone"),
        live_link: Some("https://axiom-pulse-clone-gamma.vercel.app"),
        demo_video: None,
        is_vignette: false,
    },
    ProjectItem {
        title: "Admin Portal Backend",
        description: "RESTful backend service built with Python and Flask featuring role-based API routing, authentication flows, and relational database persistence.",
        tags: &["Python", "Flask", "REST API"],
        image_path: "/assets/admin-portal-backend-thumbnail.avif",
        github_link: Some("https://github.com/darshan-gowdaa/admin-portal-backend-py-flask"),
        live_link: None,
        demo_video: Some("https://drive.google.com/file/d/1d-CmdBSWoVJl9tIseu0rKCgbN8Hsqudk/view"),
        is_vignette: false,
    },
    ProjectItem {
        title: "Headlines Hub",
        description: "News aggregator backed by NewsAPI with infinite scrolling, category filtering, and a responsive reader interface in React and Vite.",
        tags: &["React", "API Integration", "News"],
        image_path: "/assets/headlines-hub-thumbnail.avif",
        github_link: Some("https://github.com/darshan-gowdaa/headlinesHub-React"),
        live_link: Some("https://headlineshub-react.vercel.app/"),
        demo_video: None,
        is_vignette: false,
    },
    ProjectItem {
        title: "WSL Hadoop Ecosystem Installer",
        description: "Automated Hadoop ecosystem installer for WSL Ubuntu providing an interactive CLI menu to provision Hadoop, Spark, Kafka, Pig, Hive, and Eclipse IDE.",
        tags: &["WSL", "Bash", "Hadoop", "Ubuntu"],
        image_path: "/assets/wsl-hadoop-installer-thumbnail.avif",
        github_link: Some("https://github.com/darshan-gowdaa/wsl-hadoop-installer"),
        live_link: None,
        demo_video: None,
        is_vignette: false,
    },
    ProjectItem {
        title: "EduWorld-FullStack",
        description: "Education management platform featuring admission portals, course administration, and an integrated AI assistant for student enquiries.",
        tags: &["MERN Stack", "AI Chatbot", "Management"],
        image_path: "/assets/eduworld-thumbnail.avif",
        github_link: Some("https://github.com/darshan-gowdaa/eduworld-fullstack"),
        live_link: Some("https://eduworld-phi.vercel.app/"),
        demo_video: None,
        is_vignette: false,
    },
    ProjectItem {
        title: "Login & Dashboard Panel",
        description: "Admin dashboard featuring Recharts data visualizations, user management tables, and authentication views built with Vite and Tailwind CSS.",
        tags: &["Vite + JSX", "Tailwind CSS", "Recharts"],
        image_path: "/assets/login-dashboard-thumbnail.avif",
        github_link: Some("https://github.com/darshan-gowdaa/Login-and-Dashboard-Vite"),
        live_link: Some("https://darshan-gowdaa.github.io/Login-and-Dashboard-Vite/"),
        demo_video: None,
        is_vignette: false,
    },
    ProjectItem {
        title: "Zapier Interface Clone",
        description: "Recreation of the Zapier Interfaces view implementing search filtering, dynamic table views, and typed state management with React and TypeScript.",
        tags: &["React", "TypeScript", "Tailwind CSS"],
        image_path: "/assets/zapier-clone-thumbnail.avif",
        github_link: Some("https://github.com/darshan-gowdaa/Zapier-Clone-React"),
        live_link: Some("https://darshan-gowdaa.github.io/Zapier-Clone-React/"),
        demo_video: None,
        is_vignette: false,
    },
    ProjectItem {
        title: "Expense Tracker",
        description: "Full-stack personal finance web app supporting income and expense CRUD workflows on a responsive LAMP stack.",
        tags: &["PHP", "MySQL", "JavaScript", "Bootstrap"],
        image_path: "/assets/expense-tracker-thumbnail.avif",
        github_link: Some("https://github.com/darshan-gowdaa/expense-tracker"),
        live_link: None,
        demo_video: Some("https://drive.google.com/file/d/1zOWsi7jQCVbzGqryi4eOY65X6LACZpXT/view?usp=drivesdk"),
        is_vignette: true,
    },
];

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
pub struct CertificationItem {
    pub title: &'static str,
    pub issuer: &'static str,
    pub description: &'static str,
    pub link: &'static str,
    pub icon: IconKind,
}

pub const CERTIFICATIONS: &[CertificationItem] = &[
    CertificationItem {
        title: "AWS Academy Graduate",
        issuer: "AWS Academy",
        description: "Cloud Foundations & Architecture. Gained hands-on experience with core AWS services and distributed systems.",
        link: "https://drive.google.com/drive/folders/1VSngU3XZfkpLdXzRRIWZLZrRpWLmHTQ6?usp=sharing",
        icon: IconKind::Aws,
    },
    CertificationItem {
        title: "Cybersecurity Foundation",
        issuer: "Infosys Springboard",
        description: "Comprehensive training in security protocols, risk management, and network defense strategies.",
        link: "https://drive.google.com/drive/folders/1i2oZ1cNJpIdKR3BSpGi85pGLvRn5DR2l?usp=drive_link",
        icon: IconKind::Infosys,
    },
];

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
pub struct ContactDetail {
    pub label: &'static str,
    pub value: &'static str,
    pub href: Option<&'static str>,
    pub icon: IconKind,
}

pub const CONTACT_DETAILS: &[ContactDetail] = &[
    ContactDetail {
        label: "Location",
        value: "Bengaluru, India",
        href: None,
        icon: IconKind::MapMarker,
    },
    ContactDetail {
        label: "Email",
        value: "darshangowdaa223@gmail.com",
        href: Some("mailto:darshangowdaa223@gmail.com"),
        icon: IconKind::Envelope,
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn portfolio_collections_match_expected_counts() {
        assert_eq!(NAV_LINKS.len(), 7);
        assert_eq!(SKILLS.len(), 15);
        assert_eq!(TIMELINE_ITEMS.len(), 3);
        assert_eq!(PROJECTS.len(), 12);
        assert_eq!(CERTIFICATIONS.len(), 2);
        assert!(PROJECTS
            .iter()
            .all(|p| !p.title.is_empty() && !p.tags.is_empty()));
    }
}
