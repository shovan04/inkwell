import { contextBridge, ipcRenderer } from "electron";

export interface AppInfo {
	version: string;
	electron: string;
	chrome: string;
	node: string;
	platform: NodeJS.Platform;
	dataDir: string;
	packaged: boolean;
}

const api = {
	platform: process.platform,

	loadData: (): Promise<unknown | null> => ipcRenderer.invoke("data:load"),
	saveData: (payload: unknown): Promise<{ ok: boolean; error?: string }> =>
		ipcRenderer.invoke("data:save", payload),
	getDataPath: (): Promise<string> => ipcRenderer.invoke("data:path"),
	openDataFolder: (): Promise<void> => ipcRenderer.invoke("data:open-folder"),

	exportFile: (args: {
		defaultName: string;
		content: string;
		ext: string;
		label: string;
	}): Promise<string | { error: string } | null> =>
		ipcRenderer.invoke("file:export", args),
	exportBackup: (args: {
		defaultName: string;
		content: string;
	}): Promise<string | { error: string } | null> =>
		ipcRenderer.invoke("backup:export", args),
	importBackup: (): Promise<{
		ok: boolean;
		canceled?: boolean;
		path?: string;
		parsed?: unknown;
		error?: string;
	}> => ipcRenderer.invoke("backup:import"),
	pickMarkdownFiles: (): Promise<{ name: string; content: string }[]> =>
		ipcRenderer.invoke("file:pick-markdown"),

	openExternal: (url: string): Promise<void> =>
		ipcRenderer.invoke("shell:open-external", url),
	showItemInFolder: (path: string): Promise<void> =>
		ipcRenderer.invoke("shell:show-item", path),

	setWindowAppearance: (args: {
		bg: string;
		appearance: "dark" | "light";
	}): Promise<void> => ipcRenderer.invoke("window:set-appearance", args),
	appInfo: (): Promise<AppInfo> => ipcRenderer.invoke("app:info"),

	onMenuCommand: (callback: (commandId: string) => void): (() => void) => {
		const listener = (_event: unknown, commandId: string): void =>
			callback(commandId);
		ipcRenderer.on("menu:command", listener);
		return () => ipcRenderer.removeListener("menu:command", listener);
	},
};

export type InkwellApi = typeof api;

contextBridge.exposeInMainWorld("api", api);
