import { useEffect } from "react";
import { getCurrentWebview } from "@tauri-apps/api/webview";

import { Card } from "@/components/ui/card";
import {
	Upload,
	UploadDropzone,
	UploadDropzoneDescription,
	UploadDropzoneHeader,
	UploadDropzoneMedia,
	UploadDropzoneTitle,
} from "@/components/ui/upload";
import { localAdapter } from "@uploadcn/core";
import { standard_invoke } from "@/lib/utils";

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
			<Upload adapter={localAdapter()}>
				<UploadDropzone
					size="sm"
					onClick={async (e) => {
						e.preventDefault();
						e.stopPropagation();
						await standard_invoke("upload_files_with_dialog");
					}}
				>
					<UploadDropzoneHeader>
						<UploadDropzoneMedia />

						<UploadDropzoneTitle>Dropzone</UploadDropzoneTitle>
						<UploadDropzoneDescription>
							Upload images or videos
						</UploadDropzoneDescription>
					</UploadDropzoneHeader>
				</UploadDropzone>
			</Upload>
			<Card className="flex-1"></Card>
		</div>
	);
}
export default UploadSidebar;
