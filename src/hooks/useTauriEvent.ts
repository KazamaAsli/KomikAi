import { useEffect, useCallback } from 'react';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';

/**
 * React hook to listen for Tauri events.
 * Automatically cleans up listener on unmount.
 */
export function useTauriEvent<T>(
  eventName: string,
  handler: (payload: T) => void,
  deps: unknown[] = [],
) {
  const stableHandler = useCallback(handler, deps);

  useEffect(() => {
    let unlisten: UnlistenFn | undefined;

    const setup = async () => {
      unlisten = await listen<T>(eventName, (event) => {
        stableHandler(event.payload);
      });
    };

    setup();

    return () => {
      if (unlisten) {
        unlisten();
      }
    };
  }, [eventName, stableHandler]);
}

/**
 * Hook for processing status events (OCR, Translation progress)
 */
export function useProcessingStatus(
  onStatus: (status: import('../types').ProcessingStatus) => void,
) {
  useTauriEvent<import('../types').ProcessingStatus>('processing:status', onStatus);
}

/**
 * Hook for import progress events
 */
export function useImportProgress(
  onProgress: (progress: import('../types').ImportProgress) => void,
) {
  useTauriEvent<import('../types').ImportProgress>('import:progress', onProgress);
}
