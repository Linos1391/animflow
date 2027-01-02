import { useEffect } from "react";
import { getCurrentWebview } from "@tauri-apps/api/webview";

import { Card } from "@/components/ui/card";
import { standard_invoke } from "@/lib/utils";
import { Upload } from "lucide-react";

function UploadSidebar() {
	useEffect(() => {
		const unlisten = getCurrentWebview().onDragDropEvent(async (event) => {
			if (event.payload.type === "drop") {
				await standard_invoke("upload_files_with_paths", {
					filesPath: event.payload.paths,
				});
			}
		});

		return () => {
			unlisten.then((fn) => fn());
		};
	}, []);

	return (
		<div className="flex flex-col gap-2 h-full">
			<div
				className="outline-dashed outline-1 rounded-lg place-items-center p-4 gap-2 flex flex-col hover:bg-muted hover:outline-muted-foreground transition-colors duration-300 ease-in-out cursor-pointer"
				onClick={async (e) => {
					e.preventDefault();
					e.stopPropagation();
					await standard_invoke("upload_files_with_dialog");
				}}
			>
				<Upload className="" />
				<h2>Dropzone</h2>
				<p className="text-muted-foreground">Upload images or video</p>
			</div>
			<Card className="flex-1"></Card>
		</div>
	);
}
export default UploadSidebar;
