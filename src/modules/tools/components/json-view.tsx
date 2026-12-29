import { useMemo } from 'react';
import type { ReactElement } from 'react';

import { stringifyJson } from '../model';
import useStyles from '../style';

interface JsonViewProps {
  value: unknown;
  className?: string;
}

export function JsonView({ value, className }: JsonViewProps): ReactElement {
  const { styles, cx } = useStyles();
  const text = useMemo(() => stringifyJson(value), [value]);
  return <pre className={cx(styles.jsonView, className)}>{text}</pre>;
}
