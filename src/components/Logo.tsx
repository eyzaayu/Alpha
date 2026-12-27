import React from "react";

interface LogoProps {
  className?: string;
  title?: string;
}

/**
 * Alpha's mark: a forward-leaning A. Inline SVG so it stays crisp at any size
 * and inherits color via `currentColor`.
 */
export const Logo: React.FC<LogoProps> = ({ className = "", title }) => (
  <svg
    viewBox="0 0 32 32"
    fill="currentColor"
    fillRule="evenodd"
    className={className}
    role="img"
    aria-hidden={title ? undefined : true}
    aria-label={title}
    xmlns="http://www.w3.org/2000/svg"
  >
    <path d="M2 28 17 4h7l5 24h-7l-1.1-6H12.7L9 28zM15.8 17h4.2l-1.4-7.6z" />
  </svg>
);

/** The mark on its maroon roundel, the way the app icon wears it. */
export const LogoBadge: React.FC<LogoProps> = ({ className = "", title }) => (
  <span
    className={`grid shrink-0 place-items-center rounded-full bg-club text-white ${className}`}
  >
    <Logo className="h-[57%] w-[57%]" title={title} />
  </span>
);

export default Logo;
