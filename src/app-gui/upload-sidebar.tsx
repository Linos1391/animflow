import { Card } from "@/components/ui/card";
import {
	Upload,
	UploadDropzone,
	UploadDropzoneDescription,
	UploadDropzoneHeader,
	UploadDropzoneMedia,
	UploadDropzoneTitle,
} from "@/components/ui/upload";
import { standard_invoke } from "@/lib/utils";
import { UploadAdapter } from "@uploadcn/core";
import { useUploader } from "@uploadcn/react";

// const AnimflowAdapter: UploadAdapter = {
// 	name: "animflow",

// 	async upload({ file, signal }) {
// 		const buffer = await file.arrayBuffer();
// 		const bytes = Array.from(new Uint8Array(buffer));

// 		if (signal?.aborted) {
// 			throw new DOMException("Upload aborted", "AbortError");
// 		}

// 		const savedPath = await standard_invoke<string>("upload_file", {
// 			filename: file.name,
// 			data: bytes,
// 		});

// 		return {
// 			url: savedPath,
// 			key: file.name,
// 		};
// 	},
// };

function UploadSidebar() {
	// let uploader = useUploader({});

	return (
		<div className="flex flex-col gap-2 h-full">
			<Upload>
				<UploadDropzone size="sm">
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
