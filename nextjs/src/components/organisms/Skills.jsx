'use client';
// src/components/organisms/Skills.jsx
import { useRef, memo } from 'react';
import { motion } from 'motion/react';
import { useIsMobile } from '../../hooks/useIsMobile';
import LogoLoop from '../molecules/LogoLoop';
import { allSkills } from '../../data/skillsData';
import { trackCustomEvent } from '../../lib/analytics';

// Fast tween — 0.4s feels instant but still polished
const TWEEN = { duration: 0.4, ease: [0.25, 0.46, 0.45, 0.94] };

const Skills = () => {
  const containerRef = useRef(null);
  const isMobile = useIsMobile();

  const fadeInUp = {
    hidden: { opacity: 0, y: 20 },
    visible: { opacity: 1, y: 0, transition: TWEEN }
  };

  const fadeInRight = {
    hidden: { opacity: 0, x: 28 },
    visible: { opacity: 1, x: 0, transition: { ...TWEEN, delay: 0.1 } }
  };

  const renderSkillItem = (item, key) => (
    <a
      key={key}
      href={item.href}
      target="_blank"
      rel="noopener noreferrer"
      onClick={() =>
        trackCustomEvent('skill_click', {
          event_category: 'skills',
          event_label: item.title,
          skill_name: item.title,
          destination_url: item.href,
          outbound: true,
        })
      }
      className="flex flex-col items-center justify-center gap-4 group/skill p-4 no-underline"
      aria-label={`Learn more about ${item.title}`}
    >
      <div className={`w-24 h-24 md:w-32 md:h-32 rounded-3xl flex items-center justify-center transition-all duration-300
        ${isMobile
          ? 'bg-transparent border-none'
          : 'bg-white/5 border border-white/10 group-hover/skill:border-white/40 group-hover/skill:bg-white/10'
        }`}>
        <div className={`text-5xl md:text-6xl transition-colors duration-300
          ${isMobile
            ? 'text-white'
            : 'text-gray-400 group-hover/skill:text-white'
          }`}>
          <item.node />
        </div>
      </div>
      <span className={`text-sm md:text-base font-medium uppercase tracking-widest transition-colors duration-300
        ${isMobile
          ? 'text-white drop-shadow-md'
          : 'text-gray-500 group-hover/skill:text-white'
        }`}>
        {item.title}
      </span>
    </a>
  );

  return (
    <section id="skills" className="py-24 relative overflow-hidden section-lazy" ref={containerRef}>
      <div className="max-w-7xl mx-auto mb-16 relative z-10 px-6">
        <motion.div
          initial="hidden"
          whileInView="visible"
          viewport={{ once: true, amount: 0.1 }}
          variants={fadeInUp}
          className="text-center"
        >
          <h2 className="glass-heading text-5xl md:text-7xl font-bold text-white mb-6 font-heading tracking-tight">
            Skills
          </h2>
        </motion.div>
      </div>

      <motion.div
        initial="hidden"
        whileInView="visible"
        viewport={{ once: true, amount: 0.1 }}
        variants={fadeInRight}
        style={{ willChange: 'transform, opacity' }}
        className="w-full relative"
      >
        <div className="absolute left-0 top-0 bottom-0 w-24 md:w-48 bg-gradient-to-r from-[#050505] to-transparent z-10 pointer-events-none" />
        <div className="absolute right-0 top-0 bottom-0 w-24 md:w-48 bg-gradient-to-l from-[#050505] to-transparent z-10 pointer-events-none" />

        <LogoLoop
          logos={allSkills}
          speed={isMobile ? 140 : 180}
          hoverSpeed={isMobile ? 80 : 100}
          direction="left"
          logoHeight={isMobile ? 100 : 140}
          gap={isMobile ? 24 : 40}
          pauseOnHover={false}
          renderItem={renderSkillItem}
          scaleOnHover={false}
          fadeOut={false}
        />
      </motion.div>
    </section>
  );
};

export default memo(Skills);
