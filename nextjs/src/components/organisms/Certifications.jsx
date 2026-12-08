'use client';
// src/components/organisms/Certifications.jsx
import { memo } from 'react';
import { motion } from 'motion/react';
import { SiInfosys } from 'react-icons/si';
import { FaAws } from 'react-icons/fa';
import { NeonButton } from '../atoms/NeonButton';
import { trackCertificateView } from '../../lib/analytics';

// Snappy spring
const SPRING = { type: 'spring', stiffness: 260, damping: 24, mass: 0.6 };

const CertificationCard = ({ title, issuer, description, link, icon, index }) => {
  return (
    <motion.div
      initial={{ opacity: 0, x: index % 2 === 0 ? -28 : 28 }}
      whileInView={{ opacity: 1, x: 0 }}
      viewport={{ once: true, amount: 0.1 }}
      transition={{ ...SPRING, delay: index * 0.06 }}
      style={{ willChange: 'transform, opacity' }}
      className="cert-card group relative h-full"
    >
      <div className="h-full p-6 md:p-8 rounded-3xl bg-white/5 border border-white/15 shadow-lg transition-all duration-300 hover:border-white/30 hover:shadow-xl flex flex-col">

        <div className="flex items-start justify-between gap-4 mb-6">
          <div className="w-12 h-12 rounded-xl bg-white/5 flex items-center justify-center border border-white/10 text-2xl text-gray-300 group-hover:text-white group-hover:bg-white/10 transition-colors">
            {icon}
          </div>
          <span className="text-xs font-bold tracking-widest text-gray-500 uppercase border border-white/10 px-3 py-1 rounded-full bg-black/20">
            {issuer}
          </span>
        </div>

        <h3 className="text-xl font-bold text-white mb-3 font-heading group-hover:text-gray-200 transition-colors">
          {title}
        </h3>

        <p className="text-gray-400 text-sm leading-relaxed mb-6 flex-grow">
          {description}
        </p>

        {link && (
          <NeonButton
            href={link}
            target="_blank"
            rel="noopener noreferrer"
            onClick={() => trackCertificateView({ title, issuer, credentialUrl: link })}
            variant="default"
            className="w-full"
            aria-label={`View certification for ${title}`}
          >
            View Certificate
          </NeonButton>
        )}
      </div>
    </motion.div>
  );
};

const Certifications = () => {

  const certifications = [
    {
      title: "AWS Academy Graduate",
      issuer: "AWS Academy",
      description: "Cloud Foundations & Architecture. Gained hands-on experience with core AWS services and distributed systems.",
      link: "https://drive.google.com/drive/folders/1VSngU3XZfkpLdXzRRIWZLZrRpWLmHTQ6?usp=sharing",
      icon: <FaAws />
    },
    {
      title: "Cybersecurity Foundation",
      issuer: "Infosys Springboard",
      description: "Comprehensive training in security protocols, risk management, and network defense strategies.",
      link: "https://drive.google.com/drive/folders/1i2oZ1cNJpIdKR3BSpGi85pGLvRn5DR2l?usp=drive_link",
      icon: <SiInfosys />
    }
  ];

  return (
    <section id="certifications" className="py-24 relative overflow-hidden section-lazy">
      <div className="max-w-7xl mx-auto px-6 relative z-10">

        <motion.div
          initial={{ y: 20, opacity: 0 }}
          whileInView={{ y: 0, opacity: 1 }}
          viewport={{ once: true, amount: 0.1 }}
          transition={{ duration: 0.4, ease: [0.25, 0.46, 0.45, 0.94] }}
          style={{ willChange: 'transform, opacity' }}
          className="cert-header flex flex-col items-center text-center mb-16"
        >
          <h2 className="glass-heading text-5xl md:text-7xl font-bold text-white mb-6 font-heading tracking-tight">
            Certifications
          </h2>
        </motion.div>

        <div className="cert-grid grid grid-cols-1 md:grid-cols-2 gap-6 md:gap-8 max-w-4xl mx-auto">
          {certifications.map((cert, index) => (
            <CertificationCard key={index} index={index} {...cert} />
          ))}
        </div>

      </div>
    </section>
  );
};

export default memo(Certifications);
