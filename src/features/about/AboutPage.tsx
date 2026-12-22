import { useQuery } from "@tanstack/react-query";
import { getVersion } from "@tauri-apps/api/app";
import { useState } from "react";

import appIcon from "../../assets/app-icon.svg";
import { ExternalLink } from "../../components/ExternalLink";
import { Wordmark } from "../../components/Wordmark";
import { he } from "../../i18n/he";
import { errorMessage } from "../../lib/errorMessage";
import { LICENSE_URL, SOURCE_URL } from "../../lib/links";
import "./AboutPage.css";

export function AboutPage() {
  const version = useQuery({ queryKey: ["version"], queryFn: getVersion, staleTime: Infinity });
  const [linkError, setLinkError] = useState<unknown>(null);

  return (
    <main className="about-page">
      <h1 className="about-page__title">{he.nav.about}</h1>
      <img className="about-page__icon" src={appIcon} alt="" />
      <Wordmark className="about-page__wordmark" />
      {version.isSuccess && (
        <span className="about-page__version">{he.about.version(version.data)}</span>
      )}
      <p className="about-page__description">{he.about.description}</p>
      <div className="about-page__links">
        <ExternalLink href={SOURCE_URL} onError={setLinkError}>
          {he.about.source}
        </ExternalLink>
        <ExternalLink href={LICENSE_URL} onError={setLinkError}>
          {he.about.license}
        </ExternalLink>
      </div>
      {linkError !== null && (
        <p className="about-page__error" role="alert">
          {errorMessage(linkError)}
        </p>
      )}
    </main>
  );
}
