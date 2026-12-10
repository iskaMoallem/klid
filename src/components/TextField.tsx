import { useId } from "react";

import "./TextField.css";

type TextFieldProps = {
  label: string;
  value: string;
  onChange: (value: string) => void;
  placeholder?: string;
  isMultiline?: boolean;
};

export function TextField({
  label,
  value,
  onChange,
  placeholder,
  isMultiline = false,
}: TextFieldProps) {
  const id = useId();
  const inputProps = {
    id,
    className: "text-field__input",
    value,
    placeholder,
    onChange: (event: { target: { value: string } }) => onChange(event.target.value),
  };
  return (
    <div className="text-field">
      <label className="text-field__label" htmlFor={id}>
        {label}
      </label>
      {isMultiline ? (
        <textarea rows={4} dir="auto" {...inputProps} />
      ) : (
        <input dir="auto" {...inputProps} />
      )}
    </div>
  );
}
