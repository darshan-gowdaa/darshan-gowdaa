'use client';
// src/lib/analytics.js
import { sendGAEvent } from '@next/third-parties/google';

const isDev = process.env.NODE_ENV === 'development';

// make sure window is there, then push to GTM dataLayer
export const pushToDataLayer = (payload) => {
  if (typeof window === 'undefined') return;
  window.dataLayer = window.dataLayer || [];
  window.dataLayer.push(payload);

  if (isDev) {
    console.log(
      '%c[GTM dataLayer]%c',
      'background: #0ea5e9; color: white; padding: 2px 6px; border-radius: 4px; font-weight: bold;',
      '',
      payload
    );
  }
};

// send event straight to GA4
export const trackGA = (eventName, params = {}) => {
  if (typeof window === 'undefined') return;
  try {
    sendGAEvent('event', eventName, params);
  } catch (err) {
    if (isDev) console.warn('[GA4] Event dispatch failed:', err);
  }

  if (isDev) {
    console.log(
      `%c[GA4 Event] %c${eventName}`,
      'background: #f59e0b; color: black; padding: 2px 6px; border-radius: 4px; font-weight: bold;',
      'color: #f59e0b; font-weight: bold;',
      params
    );
  }
};

// helper to fire both GTM and GA4 so we don't have to call both every time
export const trackCustomEvent = (eventName, params = {}) => {
  const enrichedParams = {
    ...params,
    page_location: typeof window !== 'undefined' ? window.location.href : '',
    page_path: typeof window !== 'undefined' ? window.location.pathname : '',
  };

  // push to GTM
  pushToDataLayer({
    event: eventName,
    ...enrichedParams,
  });

  // push to GA4
  trackGA(eventName, enrichedParams);
};

// portfolio tracking helpers

// nav links
export const trackNavClick = (sectionName) => {
  trackCustomEvent('navigation_click', {
    event_category: 'navigation',
    event_label: sectionName,
    destination_section: sectionName.toLowerCase(),
  });
};

// cta buttons (hero, hire me, etc)
export const trackCTAClick = (buttonName, destination, location = 'hero') => {
  trackCustomEvent('cta_click', {
    event_category: 'cta_interaction',
    event_label: buttonName,
    button_name: buttonName,
    destination,
    component_location: location,
  });
};

// social links (github, linkedin, etc)
export const trackSocialClick = (platform, destinationUrl) => {
  trackCustomEvent('social_click', {
    event_category: 'social_engagement',
    event_label: platform,
    social_platform: platform,
    destination_url: destinationUrl,
    outbound: true,
  });
};

// project link clicks (live demo, code, video)
export const trackProjectInteraction = ({ projectName, actionType, destinationUrl, tags = [] }) => {
  trackCustomEvent('project_interaction', {
    event_category: 'projects',
    event_action: actionType, // 'view_code' | 'view_live' | 'view_demo'
    event_label: `${projectName} - ${actionType}`,
    project_name: projectName,
    action_type: actionType,
    destination_url: destinationUrl,
    project_tags: Array.isArray(tags) ? tags.join(', ') : tags,
    outbound: true,
  });
};

// certificate / badge clicks
export const trackCertificateView = ({ title, issuer, credentialUrl }) => {
  trackCustomEvent('certificate_view', {
    event_category: 'credentials',
    event_label: `${title} (${issuer})`,
    certificate_title: title,
    certificate_issuer: issuer,
    destination_url: credentialUrl,
    outbound: true,
  });
};

// when user starts typing in contact form
export const trackFormStart = (formName = 'contact_form') => {
  trackCustomEvent('form_start', {
    event_category: 'form_engagement',
    event_label: formName,
    form_name: formName,
  });
};

// contact form submit (works or error)
export const trackFormSubmit = ({
  formName = 'contact_form',
  success = true,
  errorMessage = null,
  subject = '',
}) => {
  if (success) {
    trackCustomEvent('generate_lead', {
      event_category: 'lead_generation',
      event_label: formName,
      form_name: formName,
      form_status: 'success',
      lead_type: 'portfolio_contact',
      inquiry_subject: subject,
    });
  } else {
    trackCustomEvent('form_error', {
      event_category: 'form_engagement',
      event_label: `${formName}_error`,
      form_name: formName,
      form_status: 'failure',
      error_message: errorMessage || 'Validation error',
    });
  }
};
