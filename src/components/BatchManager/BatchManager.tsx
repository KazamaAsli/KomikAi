import React, { useEffect, useState } from 'react';
import { useBatchStore, type JobInfo } from '../../stores/batchStore';

const JOB_TYPE_ICONS: Record<string, string> = {
  ocr: '📝',
  bubble_detection: '🫧',
  translation: '🌐',
  overlay_preparation: '🎨',
  image_processing: '🖼',
};

const STATUS_CLASSES: Record<string, string> = {
  queued: 'badge-format',
  running: 'badge-active',
  paused: 'badge-warning',
  completed: 'badge-success',
  failed: 'badge-error',
  cancelled: '',
};

const STATUS_ICONS: Record<string, string> = {
  queued: '⏳',
  running: '🔄',
  paused: '⏸',
  completed: '✅',
  failed: '❌',
  cancelled: '🚫',
};

function formatDuration(secs: number | null | undefined): string {
  if (secs == null) return '-';
  if (secs < 60) return `${secs.toFixed(1)}s`;
  if (secs < 3600) return `${Math.floor(secs / 60)}m ${(secs % 60).toFixed(0)}s`;
  const h = Math.floor(secs / 3600);
  const m = Math.floor((secs % 3600) / 60);
  return `${h}h ${m}m`;
}

function formatDate(ts: string | null | undefined): string {
  if (!ts) return '-';
  try {
    const d = new Date(parseInt(ts, 10) * 1000);
    return d.toLocaleString();
  } catch {
    return ts;
  }
}

/** Individual job card component */
const JobCard: React.FC<{
  job: JobInfo;
  onCancel: (id: string) => void;
  onRetry: (id: string) => void;
  onViewLogs: (id: string) => void;
}> = ({ job, onCancel, onRetry, onViewLogs }) => {
  const progress = job.total_items > 0
    ? ((job.completed_items + job.failed_items) / job.total_items) * 100
    : 0;

  const isRunning = job.status === 'running';
  const isFailed = job.status === 'failed';
  const isTerminal = ['completed', 'failed', 'cancelled'].includes(job.status);

  return (
    <div className={`batch-job-card ${isRunning ? 'batch-job-running' : ''} ${isFailed ? 'batch-job-failed' : ''}`}>
      <div className="batch-job-header">
        <span className="batch-job-icon">{JOB_TYPE_ICONS[job.job_type] || '📋'}</span>
        <span className="batch-job-type">{job.job_type.replace('_', ' ').toUpperCase()}</span>
        <span className={`batch-job-status ${STATUS_CLASSES[job.status] || ''}`}>
          {STATUS_ICONS[job.status] || '❓'} {job.status}
        </span>
        <span className="batch-job-priority">P{job.priority}</span>
      </div>

      <div className="batch-job-details">
        <div className="batch-job-detail">
          <span className="detail-label">Comic</span>
          <span className="detail-value">#{job.comic_id}</span>
        </div>
        <div className="batch-job-detail">
          <span className="detail-label">Pages</span>
          <span className="detail-value">
            {job.page_start != null ? `${job.page_start}–${job.page_end ?? '?'}` : `${job.total_items} total`}
          </span>
        </div>
        <div className="batch-job-detail">
          <span className="detail-label">Progress</span>
          <span className="detail-value">{job.completed_items}/{job.total_items}</span>
        </div>
        <div className="batch-job-detail">
          <span className="detail-label">Duration</span>
          <span className="detail-value">{formatDuration(job.duration_secs)}</span>
        </div>
        <div className="batch-job-detail">
          <span className="detail-label">Created</span>
          <span className="detail-value">{formatDate(job.created_at)}</span>
        </div>
        {job.current_item && (
          <div className="batch-job-detail">
            <span className="detail-label">Current</span>
            <span className="detail-value batch-job-current">{job.current_item}</span>
          </div>
        )}
        {job.error_message && (
          <div className="batch-job-detail batch-job-error">
            <span className="detail-label">Error</span>
            <span className="detail-value">{job.error_message}</span>
          </div>
        )}
      </div>

      <div className="batch-job-progress">
        <div className="batch-progress-bar">
          <div className="batch-progress-fill" style={{ width: `${Math.min(progress, 100)}%` }} />
        </div>
        <span className="batch-progress-text">{progress.toFixed(1)}%</span>
      </div>

      <div className="batch-job-actions">
        <button className="reader-btn" onClick={() => onViewLogs(job.id)} title="View logs">
          📋 Logs
        </button>
        {!isTerminal && job.status !== 'paused' && (
          <button className="reader-btn" onClick={() => onCancel(job.id)} title="Cancel job">
            🛑 Cancel
          </button>
        )}
        {isFailed && (
          <button className="reader-btn" onClick={() => onRetry(job.id)} title="Retry job">
            🔄 Retry
          </button>
        )}
      </div>
    </div>
  );
};

/** Log viewer modal */
const LogViewer: React.FC<{
  jobId: string;
  logs: { id: number; level: string; message: string; item_info: string | null; created_at: string }[];
  onClose: () => void;
}> = ({ jobId, logs, onClose }) => (
  <div className="reader-modal-overlay" onClick={onClose}>
    <div className="reader-modal batch-log-modal" onClick={(e) => e.stopPropagation()}>
      <div className="batch-log-header">
        <h3>Job Logs: {jobId}</h3>
        <button className="reader-btn reader-btn-small" onClick={onClose}>✕</button>
      </div>
      <div className="batch-log-content">
        {logs.length === 0 ? (
          <p className="batch-log-empty">No logs available.</p>
        ) : (
          logs.map((log) => (
            <div key={log.id} className={`batch-log-entry batch-log-${log.level}`}>
              <span className="batch-log-time">{formatDate(log.created_at)}</span>
              <span className={`batch-log-level batch-log-level-${log.level}`}>
                [{log.level.toUpperCase()}]
              </span>
              <span className="batch-log-message">{log.message}</span>
              {log.item_info && <span className="batch-log-item">({log.item_info})</span>}
            </div>
          ))
        )}
      </div>
    </div>
  </div>
);

/** Main BatchManager component */
export const BatchManager: React.FC = () => {
  const {
    jobs, queueInfo, selectedJobLogs,
    loadJobs, loadQueueInfo, loadJobLogs,
    addJob, startQueue, pauseQueue,
    cancelJob, retryJob, clearFinished,
    getJobTypes, pollQueue,
  } = useBatchStore();

  const [jobTypes, setJobTypes] = useState<string[]>([]);
  const [showAddDialog, setShowAddDialog] = useState(false);
  const [selectedJobId, setSelectedJobId] = useState<string | null>(null);
  const [filterStatus, setFilterStatus] = useState<string>('all');

  // Load data on mount
  useEffect(() => {
    loadJobs();
    loadQueueInfo();
    getJobTypes().then(setJobTypes);
  }, []);

  // Poll for updates every 3 seconds
  useEffect(() => {
    const interval = setInterval(() => pollQueue(), 3000);
    return () => clearInterval(interval);
  }, []);

  useEffect(() => {
    if (selectedJobId) {
      loadJobLogs(selectedJobId);
    }
  }, [selectedJobId]);

  // Filter jobs by status
  const filteredJobs = filterStatus === 'all'
    ? jobs
    : jobs.filter((j) => j.status === filterStatus);

  const runningJobs = jobs.filter((j) => j.status === 'running').length;
  const queuedCount = jobs.filter((j) => j.status === 'queued').length;
  const hasActiveJobs = runningJobs > 0 || queuedCount > 0;

  return (
    <div className="batch-manager">
      <div className="batch-manager-header">
        <div>
          <h2>Batch Manager</h2>
          <p className="batch-subtitle">Manage automated processing jobs</p>
        </div>
        <div className="batch-actions">
          {hasActiveJobs ? (
            <button className="reader-btn reader-btn-active" onClick={pauseQueue} title="Pause all jobs">
              ⏸ Pause
            </button>
          ) : (
            <button className="reader-btn" onClick={startQueue} disabled={queuedCount === 0} title="Start queue">
              ▶ Start
            </button>
          )}
          <button className="reader-btn" onClick={() => setShowAddDialog(true)} title="Add new job">
            + New Job
          </button>
          <button className="reader-btn" onClick={clearFinished} title="Clear finished jobs">
            🗑 Clear Finished
          </button>
          <button className="reader-btn" onClick={() => { loadJobs(); loadQueueInfo(); }} title="Refresh">
            🔄 Refresh
          </button>
        </div>
      </div>

      {/* Queue Summary */}
      {queueInfo && (
        <div className="batch-summary">
          <div className="batch-summary-item">
            <span className="batch-summary-value">{queueInfo.total_jobs}</span>
            <span className="batch-summary-label">Total</span>
          </div>
          <div className="batch-summary-item">
            <span className="batch-summary-value" style={{ color: 'var(--brand-primary-light)' }}>{queueInfo.running_jobs}</span>
            <span className="batch-summary-label">Running</span>
          </div>
          <div className="batch-summary-item">
            <span className="batch-summary-value" style={{ color: 'var(--color-warning)' }}>{queueInfo.queued_jobs}</span>
            <span className="batch-summary-label">Queued</span>
          </div>
          <div className="batch-summary-item">
            <span className="batch-summary-value" style={{ color: 'var(--color-success)' }}>{queueInfo.completed_jobs}</span>
            <span className="batch-summary-label">Completed</span>
          </div>
          <div className="batch-summary-item">
            <span className="batch-summary-value" style={{ color: 'var(--color-danger)' }}>{queueInfo.failed_jobs}</span>
            <span className="batch-summary-label">Failed</span>
          </div>
          {queueInfo.average_duration_secs != null && (
            <div className="batch-summary-item">
              <span className="batch-summary-value">{formatDuration(queueInfo.average_duration_secs)}</span>
              <span className="batch-summary-label">Avg Time</span>
            </div>
          )}
        </div>
      )}

      {/* Filter tabs */}
      <div className="batch-filter-bar">
        {['all', 'queued', 'running', 'completed', 'failed', 'cancelled', 'paused'].map((status) => (
          <button
            key={status}
            className={`filter-btn ${filterStatus === status ? 'filter-btn-active' : ''}`}
            onClick={() => setFilterStatus(status)}
          >
            {status === 'all' ? 'All' : status.charAt(0).toUpperCase() + status.slice(1)}
            <span className="batch-filter-count">
              ({status === 'all' ? jobs.length : jobs.filter((j) => j.status === status).length})
            </span>
          </button>
        ))}
      </div>

      {/* Job list */}
      <div className="batch-job-list">
        {filteredJobs.length === 0 ? (
          <div className="empty-state">
            <span className="empty-icon">📋</span>
            <h3>No Jobs</h3>
            <p>No batch jobs found. Click "New Job" to start processing.</p>
          </div>
        ) : (
          filteredJobs.map((job) => (
            <JobCard
              key={job.id}
              job={job}
              onCancel={cancelJob}
              onRetry={retryJob}
              onViewLogs={setSelectedJobId}
            />
          ))
        )}
      </div>

      {/* Log viewer modal */}
      {selectedJobId && (
        <LogViewer
          jobId={selectedJobId}
          logs={selectedJobLogs}
          onClose={() => setSelectedJobId(null)}
        />
      )}

      {/* Add job dialog */}
      {showAddDialog && (
        <AddJobDialog
          jobTypes={jobTypes}
          onAdd={async (jobType, comicId, pageStart, pageEnd, priority) => {
            await addJob(jobType, comicId, pageStart, pageEnd, priority);
            setShowAddDialog(false);
          }}
          onClose={() => setShowAddDialog(false)}
        />
      )}
    </div>
  );
};

/** Add job dialog component */
const AddJobDialog: React.FC<{
  jobTypes: string[];
  onAdd: (jobType: string, comicId: number, pageStart?: number, pageEnd?: number, priority?: number) => void;
  onClose: () => void;
}> = ({ jobTypes, onAdd, onClose }) => {
  const [jobType, setJobType] = useState(jobTypes[0] || 'ocr');
  const [comicId, setComicId] = useState('');
  const [pageStart, setPageStart] = useState('');
  const [pageEnd, setPageEnd] = useState('');
  const [priority, setPriority] = useState('0');

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    const cid = parseInt(comicId, 10);
    if (isNaN(cid) || cid <= 0) return;
    onAdd(
      jobType,
      cid,
      pageStart ? parseInt(pageStart, 10) : undefined,
      pageEnd ? parseInt(pageEnd, 10) : undefined,
      parseInt(priority, 10) || 0,
    );
  };

  return (
    <div className="reader-modal-overlay" onClick={onClose}>
      <div className="reader-modal" onClick={(e) => e.stopPropagation()}>
        <h3>Add Batch Job</h3>
        <form onSubmit={handleSubmit}>
          <div className="import-dialog-field">
            <label>Job Type</label>
            <select value={jobType} onChange={(e) => setJobType(e.target.value)} className="reader-goto-input">
              {jobTypes.map((jt) => (
                <option key={jt} value={jt}>{jt.replace('_', ' ').toUpperCase()}</option>
              ))}
            </select>
          </div>
          <div className="import-dialog-field">
            <label>Comic ID</label>
            <input type="number" min={1} value={comicId} onChange={(e) => setComicId(e.target.value)}
              required className="reader-goto-input" placeholder="Enter comic ID" />
          </div>
          <div className="import-dialog-row">
            <div className="import-dialog-field">
              <label>Page Start (optional)</label>
              <input type="number" min={1} value={pageStart} onChange={(e) => setPageStart(e.target.value)}
                className="reader-goto-input" placeholder="1" />
            </div>
            <div className="import-dialog-field">
              <label>Page End (optional)</label>
              <input type="number" min={1} value={pageEnd} onChange={(e) => setPageEnd(e.target.value)}
                className="reader-goto-input" placeholder="End" />
            </div>
          </div>
          <div className="import-dialog-field">
            <label>Priority</label>
            <input type="number" min={0} max={10} value={priority} onChange={(e) => setPriority(e.target.value)}
              className="reader-goto-input" placeholder="0 (default)" />
          </div>
          <div className="reader-modal-actions">
            <button type="submit" className="reader-btn reader-btn-primary">Add Job</button>
            <button type="button" className="reader-btn" onClick={onClose}>Cancel</button>
          </div>
        </form>
      </div>
    </div>
  );
};
