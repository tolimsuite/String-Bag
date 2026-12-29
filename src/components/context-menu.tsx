import { Dropdown } from 'antd';
import type { MenuProps } from 'antd';
import type { ReactElement, ReactNode } from 'react';

interface ContextMenuProps {
  items: MenuProps['items'];
  onClick?: MenuProps['onClick'];
  children: ReactNode;
  disabled?: boolean;
}

export function ContextMenu({
  items,
  onClick,
  children,
  disabled = false,
}: ContextMenuProps): ReactElement {
  if (disabled || !items || items.length === 0) {
    return <>{children}</>;
  }
  return (
    <Dropdown trigger={['contextMenu']} menu={{ items, onClick }}>
      {children}
    </Dropdown>
  );
}
