import { createStyles } from 'antd-style';

export default createStyles(({ css, token }) => ({
  section: css({
    marginTop: token.margin,
  }),
  stackDesc: css({
    marginTop: token.margin,
    marginBottom: 0,
  }),
  module: css({
    height: '100%',
    padding: `${token.paddingSM}px ${token.padding}px`,
    border: `1px solid ${token.colorBorderSecondary}`,
    borderRadius: token.borderRadiusLG,
    backgroundColor: token.colorFillQuaternary,
    transition: 'border-color 0.2s, background-color 0.2s',
    '&:hover': {
      borderColor: token.colorPrimaryBorder,
      backgroundColor: token.colorPrimaryBg,
    },
  }),
  moduleHeader: css({
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'space-between',
    marginBottom: token.marginXXS,
  }),
}));
