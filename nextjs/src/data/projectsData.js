import content from './portfolio-content.json';
import images from './project-images';

export const projects = content.projects.map(project => ({
  title: project.title,
  description: project.description,
  tags: project.tags,
  image: images[project.image_path.split('/').pop()],
  githubLink: project.github_link,
  liveLink: project.live_link,
  demoVideo: project.demo_video,
  isVignette: project.is_vignette,
}));
