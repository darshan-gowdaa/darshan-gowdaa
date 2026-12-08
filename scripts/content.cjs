const { execFileSync } = require('node:child_process');
const fs = require('node:fs');
const path = require('node:path');
const root = path.resolve(__dirname, '..');
const cargo = process.platform === 'win32' ? 'cargo.exe' : 'cargo';
const output = execFileSync(cargo, ['run', '--quiet', '--locked', '-p', 'portfolio-core', '--example', 'export_content'], { cwd: path.join(root, 'rust'), encoding: 'utf8' }).replace(/\r\n/g, '\n');
const dest = path.join(root, 'nextjs/src/data/portfolio-content.json');
const content = JSON.parse(output);
const supportedIcons = {
  skills: new Set(['NextJs', 'React', 'JavaScript', 'NodeJs', 'ExpressJs', 'TailwindCss', 'Python', 'MongoDb', 'MySql', 'PostgreSql', 'Docker', 'Aws', 'Vercel', 'Git', 'PowerBi']),
  timeline: new Set(['GraduationCap', 'Briefcase']),
  certifications: new Set(['Aws', 'Infosys']),
};
for (const [section, icons] of Object.entries(supportedIcons)) {
  for (const item of content[section]) {
    if (!icons.has(item.icon)) throw new Error(`Add ${item.icon} to the Next.js ${section} icon map and scripts/content.cjs.`);
  }
}
const names = [...new Set(content.projects.map(project => {
  const name = project.image_path.replace(/^\/assets\//, '');
  if (!/^[\w.-]+\.avif$/.test(name) || !fs.existsSync(path.join(root, 'nextjs/src/assets', name))) {
    throw new Error(`Missing or invalid project image: ${project.image_path}`);
  }
  return name;
}))];
const images = names.map((name, i) => `import image${i} from '../assets/${name}';`).join('\n') +
  '\n\nconst images = {\n' + names.map((name, i) => `  ${JSON.stringify(name)}: image${i},`).join('\n') + '\n};\n\nexport default images;\n';
const imageDest = path.join(root, 'nextjs/src/data/project-images.js');
if (process.argv.includes('--check')) {
  const current = fs.existsSync(dest) ? fs.readFileSync(dest, 'utf8').replace(/\r\n/g, '\n') : '';
  const currentImages = fs.existsSync(imageDest) ? fs.readFileSync(imageDest, 'utf8').replace(/\r\n/g, '\n') : '';
  if (current !== output || currentImages !== images) {
    console.error('Portfolio content is stale. Run node scripts/content.cjs and commit the result.');
    process.exitCode = 1;
  } else console.log('Portfolio content matches Rust source.');
} else {
  fs.writeFileSync(dest, output);
  fs.writeFileSync(imageDest, images);
  console.log('Updated Next.js portfolio content from Rust.');
}
