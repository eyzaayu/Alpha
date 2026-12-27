/* eslint-disable i18next/no-literal-string -- brand name is not translatable */
import React from "react";

interface WordmarkProps {
  className?: string;
}

/** The name, in the brand face (`.font-brand`). */
export const Wordmark: React.FC<WordmarkProps> = ({ className = "" }) => (
  <span
    className={`font-brand inline-block leading-none text-ink select-none ${className}`}
  >
    Alpha
  </span>
);

export default Wordmark;
