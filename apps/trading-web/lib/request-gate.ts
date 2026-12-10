/** Ignores stale responses when a newer request has started. */
export type RequestGate = {
  next(): number;
  isCurrent(id: number): boolean;
};

export function createRequestGate(): RequestGate {
  let current = 0;
  return {
    next(): number {
      current += 1;
      return current;
    },
    isCurrent(id: number): boolean {
      return id === current;
    },
  };
}
