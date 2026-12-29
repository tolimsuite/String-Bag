import {
  ApiOutlined,
  DeleteOutlined,
  EditOutlined,
  GlobalOutlined,
  SearchOutlined,
  SendOutlined,
} from '@ant-design/icons';
import type { ReactElement, ReactNode } from 'react';

const METHOD_ICONS: Record<string, ReactNode> = {
  GET: <GlobalOutlined />,
  POST: <SendOutlined />,
  PUT: <EditOutlined />,
  PATCH: <EditOutlined />,
  DELETE: <DeleteOutlined />,
  HEAD: <SearchOutlined />,
};

export function MethodIcon({ method }: { method: string }): ReactElement {
  return <>{METHOD_ICONS[method] ?? <ApiOutlined />}</>;
}
