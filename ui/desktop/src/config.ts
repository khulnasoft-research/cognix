export const getApiUrl = (endpoint: string): string => {
  const cognixApiHost = String(window.appConfig.get('COGNIX_API_HOST') || '');
  const cleanEndpoint = endpoint.startsWith('/') ? endpoint : `/${endpoint}`;
  return `${cognixApiHost}${cleanEndpoint}`;
};
