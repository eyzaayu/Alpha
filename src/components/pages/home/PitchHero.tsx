import React from "react";
import { useTranslation } from "react-i18next";
import { commands } from "@/bindings";
import { useSettings } from "@/hooks/useSettings";
import { ShortcutInput } from "@/components/settings/ShortcutInput";

/** The greeting that fits the hour, the way Indonesian splits the day. */
export const greetingFor = (
  hour: number,
): "morning" | "midday" | "afternoon" | "evening" => {
  if (hour >= 4 && hour < 11) return "morning";
  if (hour >= 11 && hour < 15) return "midday";
  if (hour >= 15 && hour < 18) return "afternoon";
  return "evening";
};

const A_MARK = "M2 28 17 4h7l5 24h-7l-1.1-6H12.7L9 28zM15.8 17h4.2l-1.4-7.6z";

/**
 * The tactics board: what one turn with Alpha is. You speak, the ball goes to
 * Alpha, and the answer goes in.
 */
const TacticsBoard: React.FC<{ className?: string }> = ({ className }) => {
  const { t } = useTranslation();
  return (
    <svg
      viewBox="0 0 520 368"
      role="img"
      aria-label={t("home.hero.board")}
      className={className}
      fontSize="17"
      fontWeight="600"
    >
      <g fill="none" stroke="#fff" strokeOpacity="0.55" strokeWidth="3">
        <path d="M70 16H504V352H70zM70 122a62 62 0 0 1 0 124" />
        <path d="M504 74H384V294H504M504 129H454V239H504M384 136.700A56 56 0 0 0 384 231.3" />
      </g>
      <path d="M505 150h11v68h-11z" fill="#f5c518" />
      <circle cx="414" cy="184" r="3.5" fill="#fff" />

      <path
        d="M130 272C170 238 202 194 230 142"
        fill="none"
        stroke="#f5c518"
        strokeWidth="4"
        strokeDasharray="9 8"
      />
      <path d="M236 131 236.6 145.4 224.3 138.800z" fill="#f5c518" />
      <path
        d="M281 112C350 120 420 140 489 178"
        fill="none"
        stroke="#f5c518"
        strokeWidth="4"
      />
      <path d="M502 185 486 184.8 493 172z" fill="#f5c518" />

      <circle
        cx="112"
        cy="290"
        r="23"
        fill="#97123f"
        stroke="#fff"
        strokeWidth="3"
      />
      <path
        d="M112 279a6 6 0 1 1 0 12 6 6 0 0 1 0-12zM101 303c1-7 5-10 11-10s10 3 11 10z"
        fill="#fff"
      />

      <circle cx="250" cy="104" r="31" fill="#fff" />
      <path
        d={A_MARK}
        transform="translate(232.5 86.5) scale(1.1)"
        fill="#97123f"
        fillRule="evenodd"
      />

      <g transform="translate(400 138)">
        <circle r="14" fill="#fff" stroke="#0d1433" strokeWidth="1.5" />
        <path d="M0-5.5 5.2-1.7 3.2 4.500H-3.200L-5.2-1.700z" fill="#0d1433" />
        <path
          d="M0-5.500V-13M5.2-1.7 12.5-4M3.2 4.5 7.6 10.700M-3.2 4.5-7.6 10.700M-5.2-1.7-12.5-4"
          stroke="#0d1433"
          strokeWidth="1.5"
          fill="none"
        />
      </g>

      <g fill="#fff">
        <text x="144" y="318">
          {t("home.hero.you")}
        </text>
        <text x="250" y="60" textAnchor="middle">
          {t("home.hero.thinks")}
        </text>
        <text x="300" y="156" textAnchor="middle">
          {t("home.hero.answer")}
        </text>
      </g>
    </svg>
  );
};

/** Home's banner: the greeting, and the one thing to press. */
export const PitchHero: React.FC = () => {
  const { t } = useTranslation();
  const { getSetting } = useSettings();
  const assistantOn = getSetting("assistant_enabled") ?? true;
  const greeting = t(
    `home.hero.greeting.${greetingFor(new Date().getHours())}`,
  );

  return (
    <section className="hero-stage mb-10 grid grid-cols-1 items-center rounded-[0.9rem] @3xl:grid-cols-[minmax(0,1fr)_minmax(0,1.3fr)]">
      <div className="flex flex-col items-start gap-6 px-8 py-8 @3xl:ps-9 @3xl:pe-0">
        <div className="flex flex-col gap-2.5">
          <h1 className="font-brand text-[clamp(2.75rem,7cqi,4rem)] leading-[0.95] text-white">
            {greeting}
            <br />
            {t("home.hero.ready")}
          </h1>
          <p className="max-w-xs text-[1.0625rem] leading-snug text-white">
            {t("home.hero.line")}
          </p>
        </div>
        {assistantOn && (
          <div className="flex flex-col items-start gap-3.5">
            <button
              type="button"
              onClick={() => void commands.toggleAssistantCall()}
              className="h-[3.25rem] cursor-pointer rounded-full bg-ball px-7 text-lg font-semibold text-[#0d1433] transition-colors hover:bg-[#ffdc5e] focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-white"
            >
              {t("home.hero.start")}
            </button>
            <ShortcutInput
              shortcutId="assistant_call"
              bare
              finish="hero"
              size="md"
            />
          </div>
        )}
      </div>
      <TacticsBoard className="hidden h-auto w-full @3xl:block" />
    </section>
  );
};
