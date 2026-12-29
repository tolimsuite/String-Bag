import { SurfaceCard } from '@/components';
import { useTranslation } from '@/locales';
import { isTauriRuntime } from '@/requests';
import { formatBytes, formatLatency, getErrorMessage } from '@/utils';
import { ApiOutlined, CheckOutlined, MinusOutlined, SendOutlined } from '@ant-design/icons';
import { Alert, Button, Input, InputNumber, Select, Spin, Tag } from 'antd';
import { useEffect, useMemo, useRef, useState } from 'react';
import type { ReactElement } from 'react';

import {
  decodeResponseBody,
  HTTP_BODY_METHODS,
  HTTP_COMMANDS,
  HTTP_DESCRIPTION_KEY,
  HTTP_METHODS,
  HTTP_TITLE_KEY,
  parseHeaderLines,
  RESPONSE_FLAGS,
  stringifyJson,
  ToolInputError,
  type HttpMethod,
  type HttpResponse,
} from '../model';
import * as api from '../requests';
import useStyles from '../style';
import { CopyButton } from './copy-button';
import { ToolIcon } from './tool-icon';

const DEFAULT_URL = 'http://127.0.0.1:1420/';

function statusTagColor(status: number): string {
  if (status >= 200 && status < 300) {
    return 'success';
  }
  if (status >= 300 && status < 400) {
    return 'processing';
  }
  if (status >= 400 && status < 500) {
    return 'warning';
  }
  return 'error';
}

type HttpStatus = 'idle' | 'loading' | 'success' | 'error';

export function HttpPanel(): ReactElement {
  const t = useTranslation();
  const { styles, cx } = useStyles();
  const [method, setMethod] = useState<HttpMethod>('GET');
  const [url, setUrl] = useState(DEFAULT_URL);
  const [headersText, setHeadersText] = useState('');
  const [body, setBody] = useState('');
  const [timeoutMs, setTimeoutMs] = useState<number | null>(null);
  const [status, setStatus] = useState<HttpStatus>('idle');
  const [response, setResponse] = useState<HttpResponse | null>(null);
  const [command, setCommand] = useState('http_request');
  const [error, setError] = useState<string | null>(null);
  const runIdRef = useRef(0);

  useEffect(
    () => () => {
      runIdRef.current += 1;
    },
    [],
  );

  const bodyEnabled = HTTP_BODY_METHODS.includes(method);

  const showFailure = (message: string) => {
    setResponse(null);
    setError(message);
    setStatus('error');
  };

  const describeError = (caught: unknown): string =>
    caught instanceof ToolInputError ? t(caught.key, caught.params) : getErrorMessage(caught);

  const execute = async (nextCommand: string, action: () => Promise<HttpResponse>) => {
    if (status === 'loading') {
      return;
    }
    if (!url.trim()) {
      showFailure(t('pages.tools.error.urlRequired'));
      return;
    }
    if (!isTauriRuntime()) {
      showFailure(t('pages.tools.offline'));
      return;
    }
    const runId = runIdRef.current + 1;
    runIdRef.current = runId;
    setStatus('loading');
    setError(null);
    try {
      const data = await action();
      if (runIdRef.current !== runId) {
        return;
      }
      setCommand(nextCommand);
      setResponse(data);
      setStatus('success');
    } catch (caught) {
      if (runIdRef.current !== runId) {
        return;
      }
      showFailure(describeError(caught));
    }
  };

  const handleRequest = () => {
    const target = url.trim();
    const payload = bodyEnabled ? body : undefined;
    const timeout = timeoutMs ?? undefined;
    void execute('http_request', () =>
      api.httpRequest({
        method,
        url: target,
        headers: parseHeaderLines(headersText),
        body: payload,
        timeoutMs: timeout,
      }),
    );
  };

  const handleQuickGet = () => {
    const target = url.trim();
    void execute('http_get', () => api.httpGet(target, parseHeaderLines(headersText)));
  };

  const handleQuickPost = () => {
    const target = url.trim();
    const payload = body;
    void execute('http_post', () => {
      const headers = parseHeaderLines(headersText);
      const contentType = headers.find(
        (header) => header.name.toLowerCase() === 'content-type',
      )?.value;
      const rest = headers.filter((header) => header.name.toLowerCase() !== 'content-type');
      return api.httpPost(target, payload, contentType, rest);
    });
  };

  const handleQuickHead = () => {
    const target = url.trim();
    void execute('http_head', () => api.httpHead(target));
  };

  const bodyPreview = useMemo(
    () => (response ? decodeResponseBody(response) : null),
    [response],
  );

  const responseText = useMemo(() => {
    if (!response) {
      return '';
    }
    const preview = decodeResponseBody(response);
    const activeFlags = RESPONSE_FLAGS.filter((flag) => response[flag.key]).map((flag) =>
      t(flag.labelKey),
    );
    return [
      `HTTP ${response.status}`,
      `${t('pages.tools.http.finalUrl')}: ${response.final_url}`,
      `${t('pages.tools.http.elapsed')}: ${formatLatency(response.elapsed_ms)}`,
      `${t('pages.tools.http.flags')}: ${activeFlags.length > 0 ? activeFlags.join(', ') : '—'}`,
      '',
      ...response.headers.map(([name, value]) => `${name}: ${value}`),
      '',
      preview.text,
    ].join('\n');
  }, [response, t]);

  const responseJson = useMemo(() => (response ? stringifyJson(response) : ''), [response]);
  const loading = status === 'loading';

  return (
    <SurfaceCard className={cx(styles.card, styles.cardWide)}>
      <div className={styles.cardHeader}>
        <span className={styles.cardIcon}>
          <ToolIcon name="http" />
        </span>
        <div className={styles.cardHeading}>
          <div className={styles.cardTitleRow}>
            <span className={styles.cardTitle}>{t(HTTP_TITLE_KEY)}</span>
            <span className={styles.commandChips}>
              {HTTP_COMMANDS.map((item) => (
                <span key={item} className={styles.commandChip}>
                  {item}
                </span>
              ))}
            </span>
          </div>
          <p className={styles.cardDesc}>{t(HTTP_DESCRIPTION_KEY)}</p>
        </div>
      </div>

      <div className={styles.httpBody}>
        <div className={styles.httpRequestRow}>
          <div className={cx(styles.field, styles.httpMethodCell)}>
            <span className={styles.fieldLabel}>{t('pages.tools.http.method')}</span>
            <Select<HttpMethod>
              className={styles.control}
              aria-label={t('pages.tools.http.method')}
              value={method}
              options={HTTP_METHODS.map((item) => ({ value: item, label: item }))}
              onChange={(value: HttpMethod) => setMethod(value)}
            />
          </div>
          <div className={cx(styles.field, styles.httpUrlCell)}>
            <span className={styles.fieldLabel}>{t('pages.tools.http.url')}</span>
            <Input
              className={cx(styles.control, styles.monoInput)}
              aria-label={t('pages.tools.http.url')}
              value={url}
              placeholder={t('pages.tools.placeholder.url')}
              onChange={(event) => setUrl(event.target.value)}
              onPressEnter={() => handleRequest()}
            />
          </div>
          <div className={cx(styles.field, styles.httpTimeoutCell)}>
            <span className={styles.fieldLabel}>{t('pages.tools.http.timeout')}</span>
            <InputNumber
              className={styles.control}
              aria-label={t('pages.tools.http.timeout')}
              value={timeoutMs}
              min={1}
              max={600000}
              step={1000}
              placeholder={t('pages.tools.placeholder.timeout')}
              onChange={(next: number | null) =>
                setTimeoutMs(typeof next === 'number' ? next : null)
              }
            />
          </div>
          <div className={styles.httpSendCell}>
            <span className={styles.fieldLabel} aria-hidden="true">
              &nbsp;
            </span>
            <Button
              type="primary"
              icon={<SendOutlined />}
              loading={loading}
              onClick={handleRequest}
            >
              {loading ? t('pages.tools.http.sending') : t('pages.tools.http.send')}
            </Button>
          </div>
        </div>

        <div className={styles.httpTextGrid}>
          <div className={cx(styles.field, !bodyEnabled && styles.fieldWide)}>
            <span className={styles.fieldLabel}>{t('pages.tools.http.headers')}</span>
            <Input.TextArea
              className={cx(styles.control, styles.monoInput)}
              aria-label={t('pages.tools.http.headers')}
              value={headersText}
              placeholder={t('pages.tools.placeholder.headers')}
              autoSize={{ minRows: 3, maxRows: 6 }}
              onChange={(event) => setHeadersText(event.target.value)}
            />
            <span className={styles.fieldHint}>{t('pages.tools.http.headersHint')}</span>
          </div>
          {bodyEnabled && (
            <div className={styles.field}>
              <span className={styles.fieldLabel}>{t('pages.tools.http.body')}</span>
              <Input.TextArea
                className={cx(styles.control, styles.monoInput)}
                aria-label={t('pages.tools.http.body')}
                value={body}
                placeholder={t('pages.tools.placeholder.body')}
                autoSize={{ minRows: 3, maxRows: 6 }}
                onChange={(event) => setBody(event.target.value)}
              />
              <span className={styles.fieldHint}>{t('pages.tools.http.bodyHint')}</span>
            </div>
          )}
        </div>

        <div className={styles.httpQuickRow}>
          <span className={styles.quickLabel}>{t('pages.tools.http.quick')}</span>
          <Button
            size="small"
            className={styles.quickButton}
            disabled={loading}
            onClick={handleQuickGet}
          >
            http_get
          </Button>
          <Button
            size="small"
            className={styles.quickButton}
            disabled={loading}
            onClick={handleQuickPost}
          >
            http_post
          </Button>
          <Button
            size="small"
            className={styles.quickButton}
            disabled={loading}
            onClick={handleQuickHead}
          >
            http_head
          </Button>
          <span className={styles.quickHint}>{t('pages.tools.http.quickHint')}</span>
        </div>

        {status === 'idle' && (
          <div className={styles.resultPanel}>
            <div className={styles.resultIdle}>
              <ApiOutlined />
              <span>{t('pages.tools.http.empty')}</span>
            </div>
          </div>
        )}

        {loading && (
          <div className={styles.resultPanel}>
            <div className={styles.resultLoading}>
              <Spin size="small" />
              <span>{t('pages.tools.http.loading')}</span>
            </div>
          </div>
        )}

        {status === 'error' && (
          <Alert
            type="error"
            showIcon
            title={t('pages.tools.http.failed')}
            description={error ?? undefined}
          />
        )}

        {status === 'success' && response && bodyPreview && (
          <div className={styles.resultPanel}>
            <div className={styles.resultHeader}>
              <span className={styles.resultTitle}>
                <ApiOutlined />
                {t('pages.tools.http.response')}
              </span>
              <div className={styles.resultActions}>
                <CopyButton
                  text={responseText}
                  label={t('pages.tools.http.copyResponse')}
                />
                <CopyButton text={responseJson} label={t('pages.tools.http.copyJson')} />
              </div>
            </div>

            <div className={styles.responseStatusRow}>
              <Tag color={statusTagColor(response.status)}>HTTP {response.status}</Tag>
              <span className={styles.commandCode}>{command}</span>
              <span className={styles.elapsedValue}>
                {t('pages.tools.http.elapsed')} {formatLatency(response.elapsed_ms)}
              </span>
            </div>

            <div className={styles.responseUrlRow}>
              <span className={styles.responseUrlLabel}>
                {t('pages.tools.http.finalUrl')}
              </span>
              <span className={styles.responseUrlValue}>{response.final_url}</span>
            </div>

            <div className={styles.flagRow}>
              {RESPONSE_FLAGS.map((flag) => {
                const active = response[flag.key];
                return (
                  <span
                    key={flag.key}
                    className={cx(styles.flagChip, active && styles.flagChipOn)}
                  >
                    {active ? <CheckOutlined /> : <MinusOutlined />}
                    {t(flag.labelKey)}
                  </span>
                );
              })}
            </div>

            <div className={styles.sectionBlock}>
              <span className={styles.sectionTitle}>
                {t('pages.tools.http.responseHeaders', { count: response.headers.length })}
              </span>
              {response.headers.length > 0 ? (
                <div className={styles.headersTable}>
                  {response.headers.map(([name, value], index) => (
                    <div key={`${name}-${index}`} className={styles.headerRow}>
                      <span className={styles.headerName}>{name}</span>
                      <span className={styles.headerValue}>{value}</span>
                    </div>
                  ))}
                </div>
              ) : (
                <span className={styles.emptyText}>{t('pages.tools.http.noHeaders')}</span>
              )}
            </div>

            <div className={styles.sectionBlock}>
              <span className={styles.sectionTitle}>
                {t('pages.tools.http.responseBody', { size: formatBytes(bodyPreview.size) })}
              </span>
              {bodyPreview.size === 0 ? (
                <span className={styles.emptyText}>{t('pages.tools.http.emptyBody')}</span>
              ) : (
                <>
                  {bodyPreview.binary && (
                    <span className={styles.bodyNote}>
                      {t('pages.tools.http.binaryBody')}
                    </span>
                  )}
                  {bodyPreview.truncated && (
                    <span className={styles.bodyNote}>
                      {t('pages.tools.http.truncated', {
                        shown: formatBytes(bodyPreview.shown),
                        total: formatBytes(bodyPreview.size),
                      })}
                    </span>
                  )}
                  <pre className={styles.bodyPre}>{bodyPreview.text}</pre>
                </>
              )}
            </div>
          </div>
        )}
      </div>
    </SurfaceCard>
  );
}
