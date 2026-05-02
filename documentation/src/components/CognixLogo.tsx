import { useColorMode } from '@docusaurus/theme-common';

export const CognixLogo = (props: { className?: string }) => {
  const { colorMode } = useColorMode();
  
  const logoSrc = colorMode === 'dark' 
    ? 'img/cognix-logo-white.png' 
    : 'img/cognix-logo-black.png';
  
  const logoAlt = 'cognix logo';

  return (
    <img
      src={logoSrc}
      alt={logoAlt}
      className={props.className}
      style={{ height: 'auto', maxWidth: '100%' }}
    />
  );
};
