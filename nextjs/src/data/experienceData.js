import { FaBriefcase, FaGraduationCap } from 'react-icons/fa';

import content from './portfolio-content.json';

const icons = { GraduationCap: FaGraduationCap, Briefcase: FaBriefcase };

export const timelineItems = content.timeline.map(item => ({
  icon: icons[item.icon], title: item.title, period: item.period,
  organization: item.organization, description: item.description,
  certificateLink: item.certificate_link || '',
}));
