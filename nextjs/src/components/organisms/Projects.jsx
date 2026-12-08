'use client';
// src/components/organisms/Projects.jsx
import React, { memo, useState, useEffect, useRef } from 'react';
import { motion } from 'motion/react';
import { FaGithub, FaExternalLinkAlt, FaPlay } from 'react-icons/fa';
import { projects } from '../../data/projectsData';
import { trackProjectInteraction, trackCustomEvent } from '../../lib/analytics';

// Snappy spring — stiffness 260, mass 0.6 feels immediate
const SPRING = { type: 'spring', stiffness: 260, damping: 24, mass: 0.6 };

// Detect mobile once — avoids double-DOM dual render per card
function useIsMobile() {
  const [isMobile, setIsMobile] = useState(() =>
    typeof window !== 'undefined' ? !window.matchMedia('(min-width: 768px)').matches : false
  );
  useEffect(() => {
    const mq = window.matchMedia('(min-width: 768px)');
    const handler = (e) => setIsMobile(!e.matches);
    mq.addEventListener('change', handler);
    return () => mq.removeEventListener('change', handler);
  }, []);
  return isMobile;
}

// Smaller travel distances — large offsets with slow springs feel heavy
const getVariants = (index, isMobile) => {
  if (isMobile) {
    const fromLeft = index % 2 === 0;
    return {
      hidden: { opacity: 0, x: fromLeft ? -24 : 24 },
      visible: { opacity: 1, x: 0 },
    };
  }
  const col = index % 3;
  if (col === 0) return { hidden: { opacity: 0, x: -28 }, visible: { opacity: 1, x: 0 } };
  if (col === 2) return { hidden: { opacity: 0, x:  28 }, visible: { opacity: 1, x: 0 } };
  return { hidden: { opacity: 0, y: 28 }, visible: { opacity: 1, y: 0 } };
};

const ActionLink = ({ href, icon: Icon, label, variant, isLiveLink, projectName, tags }) => {
  if (!href) return null;

  const isCode = label === 'Code';
  const actionType = isCode ? 'view_code' : (isLiveLink ? 'view_live' : 'view_demo');

  const handleClick = () => {
    trackProjectInteraction({
      projectName,
      actionType,
      destinationUrl: href,
      tags,
    });
  };

  if (variant === 'desktop') {
    return (
      <a
        href={href}
        target="_blank"
        rel="noopener noreferrer"
        onClick={handleClick}
        className="p-3 rounded-full bg-white/10 text-white border border-white/20 backdrop-blur-md transition-all duration-300 hover:bg-white hover:text-black hover:scale-105 active:scale-95 cursor-pointer"
        title={label}
        aria-label={`${label} for ${projectName}`}
      >
        <Icon size={isLiveLink ? 20 : 18} />
      </a>
    );
  }

  const displayLabel = isCode ? 'Code' : (isLiveLink ? 'Live' : 'Demo');
  const iconSize = isCode ? 16 : (isLiveLink ? 14 : 12);

  return (
    <a
      href={href}
      target="_blank"
      rel="noopener noreferrer"
      onClick={handleClick}
      className={`flex items-center gap-2 px-4 py-2 rounded-full text-sm font-medium border border-white/20 transition-all active:scale-95 ${
        isCode ? 'bg-white/10 text-white backdrop-blur-md active:bg-white/20' : 'bg-white/90 text-black active:bg-white'
      }`}
      aria-label={`${label} for ${projectName}`}
    >
      <Icon size={iconSize} />
      <span>{displayLabel}</span>
    </a>
  );
};

const ProjectCard = memo(({ index, isMobile, title, description, tags, image, liveLink, demoVideo, githubLink, isVignette }) => {
  const actionLink = liveLink || demoVideo;
  const isLiveLink = !!liveLink;
  const actionLabel = isLiveLink ? 'Live Demo' : 'Demo Video';
  const ActionIcon = isLiveLink ? FaExternalLinkAlt : FaPlay;

  const variants = getVariants(index, isMobile);
  // Tighter stagger — was 0.12 per row (10 cards = 1.2s for last). Now 0.06 per row.
  const delay = isMobile ? index * 0.06 : Math.floor(index / 3) * 0.08;
  const amount = isMobile ? 0.05 : 0.1;

  return (
    <motion.div
      variants={variants}
      initial="hidden"
      whileInView="visible"
      viewport={{ once: true, amount }}
      transition={{ duration: 0.4, delay, ease: [0.25, 0.46, 0.45, 0.94] }}
      style={{ willChange: 'transform, opacity' }}
      className="group relative h-full flex flex-col"
    >
      <CardInner
        title={title}
        description={description}
        tags={tags}
        image={image}
        liveLink={liveLink}
        demoVideo={demoVideo}
        githubLink={githubLink}
        isVignette={isVignette}
        actionLink={actionLink}
        isLiveLink={isLiveLink}
        actionLabel={actionLabel}
        ActionIcon={ActionIcon}
      />
    </motion.div>
  );
});

const CardInner = ({ title, description, tags, image, githubLink, isVignette, actionLink, isLiveLink, actionLabel, ActionIcon }) => (
  <div className="relative h-full bg-white/5 border border-white/15 rounded-3xl overflow-hidden shadow-lg transition-[box-shadow,border-color] duration-500 hover:shadow-xl hover:border-white/30">
    <div className="relative aspect-video overflow-hidden">
      {/* image overlays */}
      <div className={`absolute inset-0 z-10 pointer-events-none transition-all duration-500 ${isVignette ? 'shadow-[inset_0_0_30px_rgba(0,0,0,0.8)]' : ''}`} />
      <div className="absolute inset-0 bg-black/20 group-hover:bg-transparent transition-colors duration-500 z-10" />

      {/* Plain img — no lazy loading interference */}
      <img
        src={image?.src || image}
        alt={title}
        loading="lazy"
        decoding="async"
        className="w-full h-full object-cover transition-transform duration-700"
      />

      {/* desktop actions */}
      <div className="absolute inset-0 z-20 opacity-0 group-hover:opacity-100 transition-opacity duration-300 hidden md:flex items-center justify-center gap-4 bg-black/60 backdrop-blur-[2px]">
        <ActionLink
          href={githubLink}
          icon={FaGithub}
          label="Code"
          variant="desktop"
          projectName={title}
          tags={tags}
        />
        <ActionLink
          href={actionLink}
          icon={ActionIcon}
          label={actionLabel}
          variant="desktop"
          isLiveLink={isLiveLink}
          projectName={title}
          tags={tags}
        />
      </div>

      {/* mobile actions */}
      {(githubLink || actionLink) && (
        <div className="absolute bottom-0 left-0 right-0 z-20 md:hidden flex items-center justify-center gap-3 p-4 pt-12 bg-gradient-to-t from-black via-black/70 to-transparent">
          <ActionLink
            href={githubLink}
            icon={FaGithub}
            label="Code"
            variant="mobile"
            projectName={title}
            tags={tags}
          />
          <ActionLink
            href={actionLink}
            icon={ActionIcon}
            label={actionLabel}
            variant="mobile"
            isLiveLink={isLiveLink}
            projectName={title}
            tags={tags}
          />
        </div>
      )}
    </div>

    {/* project info */}
    <div className="p-6 md:p-8 flex flex-col flex-grow">
      <div className="flex flex-wrap gap-2 mb-4">
        {tags.map((tag, i) => (
          <span
            key={i}
            onClick={() => trackCustomEvent('project_tag_click', { event_category: 'projects', event_label: tag, tag_name: tag })}
            className="glass-element text-[10px] uppercase tracking-wider font-bold px-3 py-1 rounded-full text-gray-300 cursor-pointer hover:text-white hover:border-white/30 transition-colors"
          >
            {tag}
          </span>
        ))}
      </div>

      <h3 className="text-2xl font-bold text-white mb-3 font-heading leading-tight group-hover:text-gray-200 transition-colors">
        {title}
      </h3>

      <p className="text-gray-400 text-sm leading-relaxed flex-grow">
        {description}
      </p>
    </div>

    <div className="absolute bottom-0 left-0 w-full h-[2px] bg-gradient-to-r from-transparent via-white/20 to-transparent opacity-0 group-hover:opacity-100 transition-opacity duration-500" />
  </div>
);

const Projects = () => {
  const isMobile = useIsMobile();

  return (
    <section id="projects" className="py-24 relative overflow-hidden">
      <div className="max-w-7xl mx-auto px-6 relative z-10">
        <motion.div
          initial={{ y: 20, opacity: 0 }}
          whileInView={{ y: 0, opacity: 1 }}
          viewport={{ once: true, amount: 0.1 }}
          transition={{ duration: 0.4, ease: [0.25, 0.46, 0.45, 0.94] }}
          style={{ willChange: 'transform, opacity' }}
          className="text-center mb-16"
        >
          <h2 className="glass-heading text-5xl md:text-7xl font-bold text-white mb-6 font-heading tracking-tight">
            Projects
          </h2>
        </motion.div>

        <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-8 lg:gap-10">
          {projects.map((project, index) => (
            <ProjectCard
              key={index}
              index={index}
              isMobile={isMobile}
              {...project}
            />
          ))}
        </div>
      </div>
    </section>
  );
};

export default memo(Projects);
