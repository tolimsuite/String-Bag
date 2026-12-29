import { createStyles } from 'antd-style';

export default createStyles(({ css, token }) => ({
  layout: css({
    minHeight: '100dvh',
    '& .ant-pro-layout-content': {
      paddingBlock: token.paddingLG,
      paddingInline: token.paddingLG,
    },
  }),
}));
