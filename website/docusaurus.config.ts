import type { Config } from '@docusaurus/types';
import type * as Preset from '@docusaurus/preset-classic';
import { rustDark, rustLight } from './src/prism/rust.ts';

// rustdoc의 숨김 줄(`# ...`)은 사이트에서 제외
const hideRustdocLines = (content: string): string =>
    content.replace(
        /^(```rust[^\n]*\n)([\s\S]*?)^```/gm,
        (_, open: string, body: string) =>
            `${open}${body.split('\n').filter((line) => !/^\s*#( |$)/.test(line)).join('\n')}\`\`\``,
    );

const config: Config = {
  title: 'streaming-rs',
  tagline: 'Live chat and donations for Rust',
  favicon: 'img/logo.svg',
  url: 'https://mrjimin.github.io',
  baseUrl: '/streaming-rs/',
  organizationName: 'mrjimin',
  projectName: 'streaming-rs',
  trailingSlash: true,
  onBrokenLinks: 'throw',
  markdown: {
    preprocessor: ({ fileContent }) => hideRustdocLines(fileContent),
    hooks: { onBrokenMarkdownLinks: 'throw' },
  },
  i18n: {
    defaultLocale: 'en',
    locales: ['en', 'ko'],
    localeConfigs: { en: { label: 'English' }, ko: { label: '한국어' } },
  },
  presets: [
    [
      'classic',
      {
        docs: {
          routeBasePath: '/',
          sidebarPath: './sidebars.ts',
          editUrl: 'https://github.com/mrjimin/streaming-rs/tree/main/website/',
        },
        blog: false,
        theme: {
          customCss: [
            require.resolve('@fontsource/pixelify-sans/500.css'),
            require.resolve('@fontsource/pixelify-sans/700.css'),
            require.resolve('neodgm-pro/index.css'),
            './src/css/custom.css',
          ],
        },
      } satisfies Preset.Options,
    ],
  ],
  themeConfig: {
    image: process.env.DOCUSAURUS_CURRENT_LOCALE === 'ko' ? 'img/social-card-ko.png' : 'img/social-card.png',
    metadata: [{ name: 'theme-color', content: '#c24a12' }],
    colorMode: { defaultMode: 'light', respectPrefersColorScheme: false },
    navbar: {
      title: 'streaming-rs',
      logo: { alt: 'streaming-rs', src: 'img/logo.svg' },
      items: [
        { type: 'docSidebar', sidebarId: 'docs', position: 'left', label: 'Docs' },
        { href: 'https://docs.rs/streaming-rs', label: 'API', position: 'left' },
        { type: 'localeDropdown', position: 'right' },
        { href: 'https://crates.io/crates/streaming-rs', label: 'crates.io', position: 'right' },
        { href: 'https://github.com/mrjimin/streaming-rs', label: 'GitHub', position: 'right' },
      ],
    },
    footer: { style: 'light', copyright: `© ${new Date().getFullYear()} mrjimin · MIT` },
    prism: { theme: rustLight, darkTheme: rustDark, additionalLanguages: ['rust', 'toml', 'bash'] },
  } satisfies Preset.ThemeConfig,
};

export default config;
