import { toast } from "@/components/ui/toast";
import { invoke, InvokeArgs, InvokeOptions } from "@tauri-apps/api/core";
import { error } from "@tauri-apps/plugin-log";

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
		const title = isBackendError(err)
			? err.kind
			: typeof err === "string"
				? "App Error"
				: "Unknown Error";
		const description = isBackendError(err)
			? err.message
			: typeof err === "string"
				? err
				: err instanceof Error
					? err.message
					: "Something went wrong";
		toast.add({
			type: "error",
			title: title,
			description: description,
		});

		if (isBackendError(err)) {
			error(`${title}: ${description}`);
		}
	}
	return null;
}
