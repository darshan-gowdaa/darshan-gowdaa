'use client';
// src/components/organisms/Contact.jsx
import React, { useEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { motion, AnimatePresence } from 'motion/react';
import { FaMapMarkerAlt, FaEnvelope, FaGithub, FaLinkedin, FaPaperPlane, FaCheckCircle, FaExclamationCircle } from 'react-icons/fa';
import { NeonButton } from '../atoms/NeonButton';
import {
  trackFormStart,
  trackFormSubmit,
  trackSocialClick,
  trackCustomEvent,
} from '../../lib/analytics';

const InputField = ({ label, name, type = "text", placeholder, value, onChange, onFocus, isTextarea, required }) => {
  return (
    <div className="mb-6">
      <label htmlFor={name} className="block text-xs font-bold uppercase tracking-wider text-gray-400 mb-2">
        {label} {required && <span className="text-gray-300">*</span>}
      </label>
      {isTextarea ? (
        <textarea
          id={name}
          name={name}
          value={value}
          onChange={onChange}
          onFocus={onFocus}
          rows="4"
          placeholder={placeholder}
          className="w-full bg-white/5 border border-white/10 rounded-xl p-4 text-white placeholder-gray-500 focus:outline-none focus:border-white/30 focus:bg-white/10 transition-all resize-none"
        />
      ) : (
        <input
          id={name}
          type={type}
          name={name}
          value={value}
          onChange={onChange}
          onFocus={onFocus}
          placeholder={placeholder}
          className="w-full bg-white/5 border border-white/10 rounded-xl p-4 text-white placeholder-gray-500 focus:outline-none focus:border-white/30 focus:bg-white/10 transition-all"
        />
      )}
    </div>
  );
};

const ToastMessage = React.forwardRef(function ToastMessage({ toast }, ref) {
  const [mounted, setMounted] = useState(false);
  // The portal needs document.body, which is only available after hydration.
  useEffect(() => { setMounted(true); }, []); // eslint-disable-line react-hooks/set-state-in-effect
  if (!mounted) return null;
  return createPortal(
    <div className="fixed top-24 left-1/2 -translate-x-1/2 z-[100] w-full max-w-sm px-4 pointer-events-none">
      <AnimatePresence>
        {toast && (
          <motion.div
            initial={{ y: -20, opacity: 0, scale: 0.9 }}
            animate={{ y: 0, opacity: 1, scale: 1 }}
            exit={{ y: -20, opacity: 0, scale: 0.9 }}
            transition={{ duration: 0.3, type: "spring", bounce: 0.3 }}
            ref={ref}
            className={`pointer-events-auto flex items-center gap-3 p-4 rounded-xl border backdrop-blur-xl shadow-2xl ${
              toast.type === 'success'
                ? 'bg-green-500/10 border-green-500/20 text-green-400'
                : 'bg-red-500/10 border-red-500/20 text-red-400'
            }`}
          >
            {toast.type === 'success' ? <FaCheckCircle size={20} /> : <FaExclamationCircle size={20} />}
            <span className="font-medium text-sm">{toast.message}</span>
          </motion.div>
        )}
      </AnimatePresence>
    </div>,
    document.body
  );
});

const Contact = () => {
  const containerRef = useRef(null);
  const toastRef = useRef(null);
  const [formData, setFormData] = useState({ name: '', email: '', subject: '', message: '' });
  const [isSubmitting, setIsSubmitting] = useState(false);
  const [toast, setToast] = useState(null);
  const formStartedRef = useRef(false);

  const handleInputFocus = () => {
    if (!formStartedRef.current) {
      formStartedRef.current = true;
      trackFormStart('contact_form');
    }
  };

  const handleChange = (e) => {
    setFormData({ ...formData, [e.target.name]: e.target.value });
  };

  const showToast = (type, message) => {
    setToast({ type, message });
    setTimeout(() => {
      setToast(null);
    }, 5000);
  };

  const validateForm = () => {
    if (!formData.name.trim()) return "Name is required";
    if (formData.name.length < 2) return "Name must be at least 2 characters";

    const emailRegex = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;
    if (!formData.email.trim()) return "Email is required";
    if (!emailRegex.test(formData.email)) return "Please enter a valid email address";

    if (!formData.subject.trim()) return "Subject is required";
    if (formData.subject.length < 5) return "Subject must be at least 5 characters";

    if (!formData.message.trim()) return "Message is required";
    if (formData.message.length < 10) return "Message must be at least 10 characters";

    return null;
  };

  const handleSubmit = async (e) => {
    e.preventDefault();
    setToast(null);

    const validationError = validateForm();
    if (validationError) {
      trackFormSubmit({
        formName: 'contact_form',
        success: false,
        errorMessage: validationError,
      });
      showToast('error', validationError);
      return;
    }

    setIsSubmitting(true);

    const SERVICE_ID = process.env.NEXT_PUBLIC_EMAILJS_SERVICE_ID;
    const TEMPLATE_ID = process.env.NEXT_PUBLIC_EMAILJS_TEMPLATE_ID;
    const PUBLIC_KEY = process.env.NEXT_PUBLIC_EMAILJS_PUBLIC_KEY;

    const templateParams = {
      name: formData.name,
      email: formData.email,
      title: formData.subject,
      message: `Name: ${formData.name}\nEmail: ${formData.email}\nSubject: ${formData.subject}\n\nMessage:\n${formData.message}`,
      time: new Date().toLocaleString(),
    };

    try {
      const emailjs = (await import('@emailjs/browser')).default;
      await emailjs.send(SERVICE_ID, TEMPLATE_ID, templateParams, PUBLIC_KEY);
      showToast('success', 'Message sent successfully!');
      trackFormSubmit({
        formName: 'contact_form',
        success: true,
        subject: formData.subject,
      });
      formStartedRef.current = false;
      setFormData({ name: '', email: '', subject: '', message: '' });
    } catch (error) {
      if (process.env.NODE_ENV === 'development') console.error(error);
      trackFormSubmit({
        formName: 'contact_form',
        success: false,
        errorMessage: error?.text || error?.message || 'Email delivery failed',
      });
      showToast('error', 'Failed to send message. Please try again later.');
    } finally {
      setIsSubmitting(false);
    }
  };

  const contactDetails = [
    { icon: <FaMapMarkerAlt />, label: "Location", value: "Bengaluru, India" },
    { icon: <FaEnvelope />, label: "Email", value: "darshangowdaa223@gmail.com", href: "mailto:darshangowdaa223@gmail.com" }
  ];

  const socialLinks = [
    { icon: <FaGithub />, href: "https://github.com/darshan-gowdaa" },
    { icon: <FaLinkedin />, href: "https://www.linkedin.com/in/Darshan-Gowda-G-S" }
  ];

  return (
    <section ref={containerRef} id="contact" className="py-24 relative overflow-hidden section-lazy">
      <ToastMessage toast={toast} ref={toastRef} />

      <div className="max-w-7xl mx-auto px-6 relative z-10">
        <motion.div
          initial={{ y: 20, opacity: 0 }}
          whileInView={{ y: 0, opacity: 1 }}
          viewport={{ once: true, amount: 0.1 }}
          transition={{ duration: 0.4, ease: [0.25, 0.46, 0.45, 0.94] }}
          style={{ willChange: 'transform, opacity' }}
          className="contact-header text-center mb-16"
        >
          <h2 className="glass-heading text-4xl md:text-7xl font-bold text-white mb-6 font-heading tracking-tight">
            Contact Me
          </h2>
        </motion.div>

        <div className="contact-content grid md:grid-cols-2 gap-10 md:gap-24 items-start">
          <motion.div
            initial={{ x: -28, opacity: 0 }}
            whileInView={{ x: 0, opacity: 1 }}
            viewport={{ once: true, amount: 0.1 }}
            transition={{ type: 'spring', stiffness: 260, damping: 24, mass: 0.6 }}
            style={{ willChange: 'transform, opacity' }}
            className="contact-left"
          >
            <h3 className="text-2xl md:text-3xl font-bold text-white mb-6 font-heading">{"Let's collaborate"}</h3>
            <p className="text-gray-400 leading-relaxed mb-12 text-base md:text-lg">
              {"I'm currently looking for new opportunities. Whether you have a question or just want to say hi, I'll try my best to get back to you!"}
            </p>

            <div className="space-y-8 mb-12">
              {contactDetails.map((item, idx) => (
                <div key={idx} className="flex items-center gap-6">
                  <div className="w-14 h-14 rounded-full bg-white/5 border border-white/10 flex items-center justify-center text-xl text-gray-300">
                    {item.icon}
                  </div>
                  <div>
                    <span className="block text-xs font-bold uppercase tracking-wider text-gray-500 mb-1">{item.label}</span>
                    {item.href ? (
                      <a
                        href={item.href}
                        onClick={() => trackCustomEvent('email_contact_click', { event_category: 'contact', destination: item.value })}
                        className="text-lg md:text-xl text-white hover:text-gray-300 transition-colors font-medium break-all"
                      >
                        {item.value}
                      </a>
                    ) : (
                      <span className="text-lg md:text-xl text-white font-medium">{item.value}</span>
                    )}
                  </div>
                </div>
              ))}
            </div>

            <div className="border-t border-white/10 pt-10">
              <h4 className="text-sm font-bold uppercase tracking-wider text-gray-500 mb-6">Socials</h4>
              <div className="flex gap-4">
                {socialLinks.map((item, idx) => {
                  const platform = idx === 0 ? 'GitHub' : 'LinkedIn';
                  return (
                    <a
                      key={idx}
                      href={item.href}
                      target="_blank"
                      rel="noopener noreferrer"
                      onClick={() => trackSocialClick(platform, item.href)}
                      className="w-12 h-12 rounded-full bg-white/5 border border-white/10 flex items-center justify-center text-gray-300 hover:text-black hover:bg-white hover:border-white transition-all duration-300"
                      aria-label={`Visit my ${platform} profile`}
                    >
                      {item.icon}
                    </a>
                  );
                })}
              </div>
            </div>
          </motion.div>

          <motion.div
            initial={{ x: 28, opacity: 0 }}
            whileInView={{ x: 0, opacity: 1 }}
            viewport={{ once: true, amount: 0.1 }}
            transition={{ type: 'spring', stiffness: 260, damping: 24, mass: 0.6 }}
            style={{ willChange: 'transform, opacity' }}
            className="contact-right bg-white/5 border border-white/15 rounded-3xl p-6 md:p-10 shadow-xl"
          >
            <form onSubmit={handleSubmit}>
              <div className="grid grid-cols-1 md:grid-cols-2 gap-6">
                <InputField
                  label="Name"
                  name="name"
                  value={formData.name}
                  onChange={handleChange}
                  onFocus={handleInputFocus}
                  required
                />
                <InputField
                  label="Email"
                  name="email"
                  type="email"
                  value={formData.email}
                  onChange={handleChange}
                  onFocus={handleInputFocus}
                  required
                />
              </div>
              <InputField
                label="Subject"
                name="subject"
                value={formData.subject}
                onChange={handleChange}
                onFocus={handleInputFocus}
                required
              />
              <InputField
                label="Message"
                name="message"
                isTextarea
                value={formData.message}
                onChange={handleChange}
                onFocus={handleInputFocus}
                required
              />

              <NeonButton
                type="submit"
                variant="solid"
                disabled={isSubmitting}
                className="w-full mt-4 flex items-center justify-center gap-3"
              >
                {isSubmitting ? 'Sending...' : (
                  <>
                    Send Message <FaPaperPlane />
                  </>
                )}
              </NeonButton>
            </form>
          </motion.div>
        </div>
      </div>
    </section>
  );
};

export default React.memo(Contact);
