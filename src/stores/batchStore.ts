import { create } from 'zustand';
import { invoke } from '@tauri-apps/api/core';

// ─── Types ────────────────────────────────────────────────────────────────

export interface JobInfo {
  id: string;
  job_type: string;
  status: string;
  priority: number;
  retry_count: number;
  max_retries: number;
  comic_id: number | null;
  page_start: number | null;
  page_end: number | null;
  total_items: number;
  completed_items: number;
  failed_items: number;
  current_item: string | null;
  created_at: string;
  started_at: string | null;
  finished_at: string | null;
  duration_secs: number | null;
  error_message: string | null;
  config_json: string | null;
}

export interface QueueInfo {
  total_jobs: number;
  queued_jobs: number;
  running_jobs: number;
  completed_jobs: number;
  failed_jobs: number;
  cancelled_jobs: number;
  paused_jobs: number;
  average_duration_secs: number | null;
}

export interface JobLogEntry {
  id: number;
  level: string;
  message: string;
  item_info: string | null;
  created_at: string;
}

// ─── Store ────────────────────────────────────────────────────────────────

interface BatchState {
  jobs: JobInfo[];
  queueInfo: QueueInfo | null;
  selectedJobLogs: JobLogEntry[];
  isLoading: boolean;
  error: string | null;

  // Actions
  loadJobs: () => Promise<void>;
  loadQueueInfo: () => Promise<void>;
  loadJobLogs: (jobId: string) => Promise<void>;
  addJob: (jobType: string, comicId: number, pageStart?: number, pageEnd?: number, priority?: number) => Promise<void>;
  startQueue: () => Promise<void>;
  pauseQueue: () => Promise<void>;
  resumeQueue: () => Promise<void>;
  cancelJob: (jobId: string) => Promise<void>;
  retryJob: (jobId: string) => Promise<void>;
  clearFinished: () => Promise<void>;
  getJobTypes: () => Promise<string[]>;
  pollQueue: () => Promise<void>;
}

export const useBatchStore = create<BatchState>((set, get) => ({
  jobs: [],
  queueInfo: null,
  selectedJobLogs: [],
  isLoading: false,
  error: null,

  loadJobs: async () => {
    try {
      const jobs = await invoke<JobInfo[]>('list_queue_jobs');
      set({ jobs, error: null });
    } catch (e) {
      console.error('Failed to load jobs:', e);
      set({ error: String(e) });
    }
  },

  loadQueueInfo: async () => {
    try {
      const queueInfo = await invoke<QueueInfo>('get_queue_info');
      set({ queueInfo, error: null });
    } catch (e) {
      console.error('Failed to load queue info:', e);
    }
  },

  loadJobLogs: async (jobId: string) => {
    try {
      const logs = await invoke<JobLogEntry[]>('get_batch_job_logs', { jobId });
      set({ selectedJobLogs: logs });
    } catch (e) {
      console.error('Failed to load job logs:', e);
      set({ selectedJobLogs: [] });
    }
  },

  addJob: async (jobType: string, comicId: number, pageStart?: number, pageEnd?: number, priority?: number) => {
    set({ isLoading: true, error: null });
    try {
      await invoke<void>('add_batch_job', {
        jobType,
        comicId,
        pageStart: pageStart ?? null,
        pageEnd: pageEnd ?? null,
        priority: priority ?? 0,
      });
      await get().loadJobs();
      await get().loadQueueInfo();
      set({ isLoading: false });
    } catch (e) {
      console.error('Failed to add job:', e);
      set({ error: String(e), isLoading: false });
    }
  },

  startQueue: async () => {
    try {
      await invoke<void>('start_batch_queue');
      await get().loadQueueInfo();
    } catch (e) {
      console.error('Failed to start queue:', e);
      set({ error: String(e) });
    }
  },

  pauseQueue: async () => {
    try {
      await invoke<void>('pause_batch_queue');
      await get().loadQueueInfo();
    } catch (e) {
      console.error('Failed to pause queue:', e);
    }
  },

  resumeQueue: async () => {
    try {
      await invoke<void>('resume_batch_queue');
      await get().loadQueueInfo();
    } catch (e) {
      console.error('Failed to resume queue:', e);
    }
  },

  cancelJob: async (jobId: string) => {
    try {
      await invoke<void>('cancel_batch_job', { jobId });
      await get().loadJobs();
      await get().loadQueueInfo();
    } catch (e) {
      console.error('Failed to cancel job:', e);
    }
  },

  retryJob: async (jobId: string) => {
    try {
      await invoke<void>('retry_batch_job', { jobId });
      await get().loadJobs();
      await get().loadQueueInfo();
    } catch (e) {
      console.error('Failed to retry job:', e);
    }
  },

  clearFinished: async () => {
    try {
      await invoke<void>('clear_finished_jobs');
      await get().loadJobs();
      await get().loadQueueInfo();
    } catch (e) {
      console.error('Failed to clear finished jobs:', e);
    }
  },

  getJobTypes: async () => {
    try {
      return await invoke<string[]>('get_batch_job_types');
    } catch (e) {
      console.error('Failed to get job types:', e);
      return [];
    }
  },

  pollQueue: async () => {
    await Promise.all([get().loadJobs(), get().loadQueueInfo()]);
  },
}));
