import React from 'react';
import { useImportStore } from '../../stores/importStore';

function formatDuration(secs: number): string {
  if (secs < 60) return `${Math.round(secs)}s`;
  if (secs < 3600) return `${Math.floor(secs / 60)}m ${Math.round(secs % 60)}s`;
  const h = Math.floor(secs / 3600);
  const m = Math.floor((secs % 3600) / 60);
  return `${h}h ${m}m`;
}

export const ImportDialog: React.FC = () => {
  const {
    isImporting,
    progress,
    showImportDialog,
    importType,
    cancelImport,
    setShowImportDialog,
    resetProgress,
  } = useImportStore();

  if (!showImportDialog) return null;

  const isComplete = typeof progress?.status === 'string' && progress.status === 'Complete';
  const isCancelled = progress?.status === 'Cancelled';
  const isError = typeof progress?.status === 'object' && 'Error' in progress.status;
  const isActive = isImporting && !isComplete && !isCancelled && !isError;

  const total = progress?.total_pages || 0;
  const imported = progress?.imported_pages || 0;
  const skipped = progress?.skipped_pages || 0;
  const corrupt = progress?.corrupt_pages || 0;
  const percent = total > 0 ? Math.round((imported / total) * 100) : 0;

  const elapsed = progress?.elapsed_secs || 0;
  const estimated = progress?.estimated_remaining_secs;

  const handleClose = () => {
    setShowImportDialog(false);
    if (!isActive) {
      resetProgress();
    }
  };

  const handleCancel = async () => {
    await cancelImport();
  };

  const statusLabel = progress?.status
    ? typeof progress.status === 'string'
      ? progress.status
      : `Error: ${progress.status.Error}`
    : 'Starting...';

  return (
    <div className="import-dialog-overlay" onClick={handleClose}>
      <div className="import-dialog" onClick={(e) => e.stopPropagation()}>
        <div className="import-dialog-header">
          <h3>
            {importType === 'folder' ? '📁 Import Folder' : '📦 Import CBZ'}
          </h3>
          {isComplete && <span className="import-badge import-badge-success">✅ Complete</span>}
          {isCancelled && <span className="import-badge import-badge-warning">⏹ Cancelled</span>}
          {isError && <span className="import-badge import-badge-error">❌ Error</span>}
          {isActive && <span className="import-badge import-badge-active">⚙ Processing</span>}
        </div>

        {/* Current File */}
        {progress?.current_file && (
          <div className="import-current-file">
            <span className="import-file-label">File:</span>
            <span className="import-file-name">{progress.current_file}</span>
          </div>
        )}

        {/* Progress Bar */}
        <div className="import-progress-section">
          <div className="import-progress-bar-container">
            <div
              className={`import-progress-bar ${isComplete ? 'import-progress-complete' : ''} ${isCancelled ? 'import-progress-cancelled' : ''} ${isError ? 'import-progress-error' : ''}`}
              style={{ width: `${Math.min(percent, 100)}%` }}
            />
          </div>
          <div className="import-progress-text">
            <span>{percent}%</span>
            <span>{imported}/{total} pages</span>
          </div>
        </div>

        {/* Stats */}
        <div className="import-stats">
          <div className="import-stat">
            <span className="import-stat-label">Status</span>
            <span className="import-stat-value">{statusLabel}</span>
          </div>
          {elapsed > 0 && (
            <div className="import-stat">
              <span className="import-stat-label">Elapsed</span>
              <span className="import-stat-value">{formatDuration(elapsed)}</span>
            </div>
          )}
          {estimated !== undefined && estimated !== null && isActive && (
            <div className="import-stat">
              <span className="import-stat-label">Estimated</span>
              <span className="import-stat-value">~{formatDuration(estimated)}</span>
            </div>
          )}
          {(skipped > 0 || corrupt > 0) && (
            <>
              {skipped > 0 && (
                <div className="import-stat">
                  <span className="import-stat-label">Skipped</span>
                  <span className="import-stat-value import-stat-warning">{skipped}</span>
                </div>
              )}
              {corrupt > 0 && (
                <div className="import-stat">
                  <span className="import-stat-label">Corrupt</span>
                  <span className="import-stat-value import-stat-error">{corrupt}</span>
                </div>
              )}
            </>
          )}
        </div>

        {/* Actions */}
        <div className="import-dialog-actions">
          {isActive && (
            <button className="import-btn import-btn-cancel" onClick={handleCancel}>
              ⏹ Cancel Import
            </button>
          )}
          {!isActive && (
            <button className="import-btn import-btn-close" onClick={handleClose}>
              {isComplete ? 'Done' : 'Close'}
            </button>
          )}
        </div>
      </div>
    </div>
  );
};
