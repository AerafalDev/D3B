import { Check, Circle } from "lucide-react";
import { useId } from "react";
import { useTranslation } from "react-i18next";

import { usePlayed } from "@/characters/played/played-store.ts";
import { useRelay } from "@/relay/relay-store.ts";
import { firstSteps } from "./first-steps-state.ts";

/** Whether a first step is still to do: the list shows until all are done, and again if one falls back. */
export function useFirstStepsShown(): boolean {
  const relay = useRelay((store) => store.status);
  const played = usePlayed((store) => store.played);
  return firstSteps(relay, played).some((step) => !step.done);
}

/**
 * The first steps in the editor area's watermark (E8, the owner, 2026-12-01): each step ticked live, the next one to
 * do saying how; gone once all are done.
 */
export function FirstSteps() {
  const { t } = useTranslation();
  const relay = useRelay((store) => store.status);
  const played = usePlayed((store) => store.played);
  const steps = firstSteps(relay, played);
  const next = steps.find((step) => !step.done)?.id;
  const title = useId();
  return (
    <section aria-labelledby={title} className="flex w-full max-w-90 flex-col gap-2 px-4">
      <h2 id={title} className="text-text-muted text-small tracking-label font-semibold uppercase">
        {t("onboarding.title")}
      </h2>
      <ol className="flex flex-col gap-2">
        {steps.map((step) => (
          <li key={step.id} className="flex items-start gap-2 text-xs">
            {step.done ? (
              <Check aria-hidden="true" size={14} strokeWidth={2} className="text-success mt-0.5 shrink-0" />
            ) : (
              <Circle aria-hidden="true" size={14} strokeWidth={1.5} className="text-text-faint mt-0.5 shrink-0" />
            )}
            <span className="flex flex-col gap-0.5">
              <span className={step.done ? "text-text-muted" : "text-text"}>
                {t(`onboarding.steps.${step.id}.title`)}
                <span className="sr-only">{step.done ? t("onboarding.done") : t("onboarding.toDo")}</span>
              </span>
              {step.id === next && <span className="text-text-muted">{t(`onboarding.steps.${step.id}.how`)}</span>}
            </span>
          </li>
        ))}
      </ol>
    </section>
  );
}
