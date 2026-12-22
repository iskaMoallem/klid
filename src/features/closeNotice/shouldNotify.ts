export function shouldNotify(notifyOnClose: boolean, alreadyShown: boolean): boolean {
  return notifyOnClose && !alreadyShown;
}
