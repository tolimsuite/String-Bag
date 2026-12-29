import { Flex, Spin } from 'antd';
import type { ReactElement } from 'react';

export default function PageLoading(): ReactElement {
  return (
    <Flex justify="center" style={{ padding: '96px 0' }}>
      <Spin size="large" />
    </Flex>
  );
}
