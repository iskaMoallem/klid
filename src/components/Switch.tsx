import "./Switch.css";

type SwitchProps = {
  label: string;
  isChecked: boolean;
  isDisabled?: boolean;
  onChange: (isChecked: boolean) => void;
};

export function Switch({ label, isChecked, isDisabled = false, onChange }: SwitchProps) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={isChecked}
      aria-label={label}
      title={label}
      disabled={isDisabled}
      className="switch"
      onClick={() => onChange(!isChecked)}
    >
      <span className="switch__thumb" />
    </button>
  );
}
