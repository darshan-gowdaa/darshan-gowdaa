import {
  FaReact, FaNodeJs, FaGitAlt, FaAws, FaChartLine
} from 'react-icons/fa';
import {
  SiJavascript, SiTailwindcss, SiMongodb, SiMysql,
  SiPython, SiExpress, SiDocker, SiNextdotjs, SiVercel, SiPostgresql
} from 'react-icons/si';

import content from './portfolio-content.json';

const icons = {
  NextJs: SiNextdotjs, React: FaReact, JavaScript: SiJavascript,
  NodeJs: FaNodeJs, ExpressJs: SiExpress, TailwindCss: SiTailwindcss,
  Python: SiPython, MongoDb: SiMongodb, MySql: SiMysql,
  PostgreSql: SiPostgresql, Docker: SiDocker, Aws: FaAws,
  Vercel: SiVercel, Git: FaGitAlt, PowerBi: FaChartLine,
};

export const allSkills = content.skills.map(skill => ({
  node: icons[skill.icon], title: skill.title, href: skill.href,
}));
