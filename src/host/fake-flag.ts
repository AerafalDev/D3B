let installed = false;

/** Marks the fake host installed, which only `installFakeHost` does. */
export function markFakeHost(): void {
  installed = true;
}

/** Whether the page runs on the fake host rather than the back end: the status bar says so. */
export function onFakeHost(): boolean {
  return installed;
}
