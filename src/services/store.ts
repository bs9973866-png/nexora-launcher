import { create } from 'zustand';
import { invoke } from '@tauri-apps/api/core';

export interface Account {
  id: string;
  account_type: 'microsoft' | 'elyby' | 'offline';
  username: string;
  uuid: string;
  is_active: boolean;
  skin_url?: string;
  cape_url?: string;
  email?: string;
  created_at: string;
  updated_at: string;
}

export interface Profile {
  id: string;
  name: string;
  version: string;
  loader: string;
  loader_version?: string;
  java_path?: string;
  java_args: string;
  min_ram: number;
  max_ram: number;
  game_dir?: string;
  is_active: boolean;
  icon?: string;
  mod_count?: number;
  created_at: string;
  updated_at: string;
}

export interface Settings {
  language: string;
  theme: string;
  animations: boolean;
  close_launcher_on_launch: boolean;
  auto_update: boolean;
  concurrent_downloads: number;
  game_resolution_width: number;
  game_resolution_height: number;
  fullscreen: boolean;
  custom_java_path?: string;
  default_min_ram: number;
  default_max_ram: number;
  custom_jvm_args?: string;
  discord_rpc: boolean;
  show_snapshots: boolean;
  game_dir_override?: string;
}

interface AppState {
  // Data
  accounts: Account[];
  activeAccount: Account | null;
  profiles: Profile[];
  activeProfile: Profile | null;
  settings: Settings | null;
  
  // UI State
  isLaunching: boolean;
  launchProgress: number;
  launchStage: string;
  
  // Actions
  init: () => Promise<void>;
  loadAccounts: () => Promise<void>;
  loadProfiles: () => Promise<void>;
  loadSettings: () => Promise<void>;
  setActiveAccount: (id: string) => Promise<void>;
  setActiveProfile: (id: string) => Promise<void>;
  setLaunching: (v: boolean) => void;
  setLaunchProgress: (progress: number, stage: string) => void;
  refreshAll: () => Promise<void>;
}

const defaultSettings: Settings = {
  language: 'en',
  theme: 'dark',
  animations: true,
  close_launcher_on_launch: false,
  auto_update: true,
  concurrent_downloads: 4,
  game_resolution_width: 1280,
  game_resolution_height: 720,
  fullscreen: false,
  default_min_ram: 1024,
  default_max_ram: 4096,
  discord_rpc: false,
  show_snapshots: false,
};

export const useStore = create<AppState>((set, get) => ({
  accounts: [],
  activeAccount: null,
  profiles: [],
  activeProfile: null,
  settings: null,
  isLaunching: false,
  launchProgress: 0,
  launchStage: '',

  init: async () => {
    await Promise.all([
      get().loadAccounts(),
      get().loadProfiles(),
      get().loadSettings(),
    ]);
  },

  loadAccounts: async () => {
    try {
      const accounts: Account[] = await invoke('get_accounts');
      const active = accounts.find(a => a.is_active) || null;
      set({ accounts, activeAccount: active });
    } catch (err) {
      console.error('Failed to load accounts:', err);
      set({ accounts: [], activeAccount: null });
    }
  },

  loadProfiles: async () => {
    try {
      const profiles: Profile[] = await invoke('get_profiles');
      const active = profiles.find(p => p.is_active) || profiles[0] || null;
      set({ profiles, activeProfile: active });
    } catch (err) {
      console.error('Failed to load profiles:', err);
      set({ profiles: [], activeProfile: null });
    }
  },

  loadSettings: async () => {
    try {
      const settings: Settings = await invoke('get_settings');
      set({ settings });
    } catch (err) {
      console.error('Failed to load settings:', err);
      set({ settings: defaultSettings });
    }
  },

  setActiveAccount: async (id: string) => {
    try {
      await invoke('set_active_account', { accountId: id });
      await get().loadAccounts();
    } catch (err) {
      console.error('Failed to set active account:', err);
    }
  },

  setActiveProfile: async (id: string) => {
    try {
      await invoke('set_active_profile', { id });
      await get().loadProfiles();
    } catch (err) {
      console.error('Failed to set active profile:', err);
    }
  },

  setLaunching: (v) => set({ isLaunching: v }),
  
  setLaunchProgress: (progress, stage) => set({ 
    launchProgress: progress, 
    launchStage: stage 
  }),

  refreshAll: async () => {
    await get().init();
  },
}));
