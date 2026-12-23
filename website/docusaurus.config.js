import { themes } from 'prism-react-renderer';

export default {
  title: 'streaming-rs',
  tagline: '방송 채팅·후원 Rust 라이브러리',
  favicon: 'img/logo.svg',
  url: 'https://mrjimin.github.io',
  baseUrl: '/streaming-rs/',
  organizationName: 'mrjimin',
  projectName: 'streaming-rs',
  trailingSlash: true,
  onBrokenLinks: 'throw',
  markdown: { hooks: { onBrokenMarkdownLinks: 'throw' } },
  i18n: { defaultLocale: 'ko', locales: ['ko'] },
  presets: [
    [
      'classic',
      {
        docs: {
          routeBasePath: '/',
          sidebarPath: './sidebars.js',
          editUrl: 'https://github.com/mrjimin/streaming-rs/tree/main/website/',
        },
        blog: false,
        theme: { customCss: './src/css/custom.css' },
      },
    ],
  ],
  themeConfig: {
    navbar: {
      title: 'streaming-rs',
      logo: { alt: 'streaming-rs', src: 'img/logo.svg' },
      items: [
        { type: 'docSidebar', sidebarId: 'docs', position: 'left', label: '문서' },
        { href: 'https://docs.rs/streaming-rs', label: 'API (docs.rs)', position: 'left' },
        { href: 'https://github.com/mrjimin/streaming-rs', label: 'GitHub', position: 'right' },
      ],
    },
    footer: { style: 'dark', copyright: `© ${new Date().getFullYear()} mrjimin` },
    prism: { theme: themes.github, darkTheme: themes.dracula, additionalLanguages: ['rust', 'toml', 'bash'] },
  },
};
