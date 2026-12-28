import { toast } from "@/components/ui/toast";
import { invoke, InvokeArgs, InvokeOptions } from "@tauri-apps/api/core";

export { cn } from "cn";

type BackendError = {
	kind: string;
	message: string;
};

function isBackendError(obj: unknown): obj is BackendError {
	return (
		typeof obj === "object" &&
		obj !== null &&
		"kind" in obj &&
		"message" in obj
	);
}

export async function standard_invoke<T>(
	cmd: string,
	args?: InvokeArgs,
	options?: InvokeOptions,
): Promise<T | null> {
	try {
		return await invoke(cmd, args, options);
	} catch (err) {
		toast.add({
			type: "error",
			title: isBackendError(err) ? err.kind : "Unknown Error",
			description: isBackendError(err)
				? err.message
				: "Something went wrong",
		});
	}
	return null;
}
