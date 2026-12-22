import appIcon from "../../assets/app-icon.svg";
import { Button } from "../../components/Button";
import { Wordmark } from "../../components/Wordmark";
import { he } from "../../i18n/he";

type IntroStepProps = {
  onNext: () => void;
};

export function IntroStep({ onNext }: IntroStepProps) {
  return (
    <section className="welcome__center">
      <img className="welcome__icon" src={appIcon} alt="" />
      <Wordmark className="welcome__wordmark" />
      <p className="welcome__text">{he.welcome.intro}</p>
      <Button variant="primary" onClick={onNext}>
        {he.welcome.start}
      </Button>
    </section>
  );
}
