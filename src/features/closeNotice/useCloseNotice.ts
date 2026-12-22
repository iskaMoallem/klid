import { sendNotification } from "@tauri-apps/plugin-notification";
import { useEffect, useRef } from "react";

import { events } from "../../bindings";
import { usePreferences } from "../../hooks/usePreferences";
import { he } from "../../i18n/he";
import { shouldNotify } from "./shouldNotify";

export function useCloseNotice() {
  const notifyOnClose = usePreferences().data?.notifyOnClose ?? false;
  const notifyOnCloseRef = useRef(notifyOnClose);
  const alreadyShownRef = useRef(false);

  useEffect(() => {
    notifyOnCloseRef.current = notifyOnClose;
  }, [notifyOnClose]);

  useEffect(() => {
    const unlisten = events.windowHidden.listen(() => {
      if (shouldNotify(notifyOnCloseRef.current, alreadyShownRef.current)) {
        alreadyShownRef.current = true;
        sendNotification({ title: he.app.name, body: he.closeNotice });
      }
    });
    return () => {
      void unlisten.then((stop) => stop());
    };
  }, []);
}
