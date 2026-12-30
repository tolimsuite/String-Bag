import { createStyles } from 'antd-style';

export default createStyles(({ css, token }) => ({
  page: css({
    display: 'flex',
    flexDirection: 'column',
    gap: token.margin,
  }),
  headerBlock: css({
    display: 'flex',
    flexDirection: 'column',
    gap: 4,
  }),
  subtitle: css({
    margin: 0,
    color: token.colorTextSecondary,
    fontSize: 13,
    lineHeight: 1.5,
  }),
  card: css({
    display: 'flex',
    flexDirection: 'column',
    gap: 14,
    height: '100%',
  }),
  cardTitleRow: css({
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'space-between',
    gap: 10,
  }),
  cardTitle: css({
    display: 'inline-flex',
    alignItems: 'center',
    gap: 8,
    color: token.colorText,
    fontSize: 15,
    fontWeight: 600,
  }),
  titleIcon: css({
    color: token.colorTextSecondary,
    fontSize: 16,
  }),
  hint: css({
    margin: 0,
    color: token.colorTextSecondary,
    fontSize: 12,
    lineHeight: 1.6,
  }),
  gridTwo: css({
    display: 'grid',
    gridTemplateColumns: 'repeat(2, minmax(0, 1fr))',
    gap: token.margin,
    alignItems: 'stretch',
    '@media (max-width: 1000px)': {
      gridTemplateColumns: 'minmax(0, 1fr)',
    },
  }),
  form: css({
    display: 'flex',
    flexDirection: 'column',
    gap: 14,
  }),
  fieldGrid: css({
    display: 'grid',
    gridTemplateColumns: 'repeat(2, minmax(0, 1fr))',
    gap: 12,
    '@media (max-width: 820px)': {
      gridTemplateColumns: 'minmax(0, 1fr)',
    },
  }),
  field: css({
    display: 'flex',
    flexDirection: 'column',
    gap: 6,
    color: token.colorText,
    fontSize: 13,
  }),
  fieldFull: css({
    gridColumn: '1 / -1',
  }),
  switchGrid: css({
    display: 'grid',
    gridTemplateColumns: 'repeat(2, minmax(0, 1fr))',
    gap: 10,
    '@media (max-width: 820px)': {
      gridTemplateColumns: 'minmax(0, 1fr)',
    },
  }),
  switchField: css({
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'space-between',
    gap: 12,
    padding: '10px 12px',
    borderRadius: 12,
    backgroundColor: token.colorFillQuaternary,
    color: token.colorText,
    fontSize: 13,
  }),
  backgroundList: css({
    display: 'flex',
    flexDirection: 'column',
    gap: 10,
  }),
  advancedLinks: css({
    display: 'flex',
    flexWrap: 'wrap',
    gap: 4,
  }),
  reloadButton: css({
    border: 0,
    borderRadius: 999,
    backgroundColor: token.colorFillQuaternary,
    color: token.colorText,
    fontWeight: 600,
    boxShadow: 'none',
    '&:hover, &:focus': {
      backgroundColor: token.colorFillTertiary,
      color: token.colorText,
    },
  }),
  footerRow: css({
    display: 'flex',
    flexWrap: 'wrap',
    alignItems: 'center',
    justifyContent: 'space-between',
    gap: 12,
    paddingTop: 4,
  }),
  registrationRow: css({
    display: 'flex',
    flexWrap: 'wrap',
    alignItems: 'center',
    gap: 8,
  }),
}));
