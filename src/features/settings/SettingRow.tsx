import type { ReactNode } from "react";

type SettingRowProps = {
  label: string;
  description?: string;
  children: ReactNode;
};

export function SettingRow({ label, description, children }: SettingRowProps) {
  return (
    <div className="setting-row">
      <div className="setting-row__text">
        <span>{label}</span>
        {description !== undefined && (
          <span className="setting-row__description">{description}</span>
        )}
      </div>
      {children}
    </div>
  );
}
