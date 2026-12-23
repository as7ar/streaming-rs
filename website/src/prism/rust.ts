import type { PrismTheme } from 'prism-react-renderer';

type Palette = Record<'text' | 'bg' | 'comment' | 'keyword' | 'type' | 'func' | 'string' | 'number' | 'macro' | 'punct', string>;

const theme = (c: Palette): PrismTheme => ({
  plain: { color: c.text, backgroundColor: c.bg },
  styles: [
    { types: ['comment'], style: { color: c.comment, fontStyle: 'italic' } },
    { types: ['keyword', 'boolean'], style: { color: c.keyword, fontWeight: 'bold' } },
    { types: ['class-name', 'type-definition', 'namespace', 'table'], style: { color: c.type } },
    { types: ['function', 'function-definition'], style: { color: c.func } },
    { types: ['string', 'char', 'attr-value'], style: { color: c.string } },
    { types: ['number', 'constant', 'key'], style: { color: c.number } },
    { types: ['macro', 'attribute', 'lifetime-annotation', 'builtin'], style: { color: c.macro } },
    { types: ['punctuation', 'operator'], style: { color: c.punct } },
  ],
});

export const rustLight = theme({
  text: '#3b2a22', bg: '#fffdfb', comment: '#9a857a', keyword: '#b7410e', type: '#8250b4',
  func: '#1f6fb2', string: '#3d7a35', number: '#b0660a', macro: '#0f7c80', punct: '#7d675c',
});

export const rustDark = theme({
  text: '#f3e7df', bg: '#2a221f', comment: '#a8958a', keyword: '#ff9b63', type: '#d2a8ff',
  func: '#86c5ff', string: '#a8d891', number: '#f5c26b', macro: '#6fd6d0', punct: '#c4aea2',
});
