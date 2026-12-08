import nextVitals from 'eslint-config-next/core-web-vitals';

const config = [
  ...nextVitals,
  { rules: { 'react/display-name': 'off', 'react/no-unescaped-entities': 'off' } },
];

export default config;
