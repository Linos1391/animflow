import { useEffect, useState } from "react";
import { getCurrentWebview } from "@tauri-apps/api/webview";

import { Card } from "@/components/ui/card";
import { standard_invoke } from "@/lib/utils";
import { Upload } from "lucide-react";
import { Button } from "@/components/ui/button";

type UploadedAssetsType = {
	[key: string]: String[];
};

type UploadSidebarProps = {
	current: boolean;
};

function UploadSidebar({ current }: UploadSidebarProps) {
	const [isUploading, setIsUploading] = useState<boolean>(false);
	const [uploadedAssets, setUploadedAssets] =
		useState<UploadedAssetsType | null>(null);

	const loadUploadedAssets = async () => {
		setUploadedAssets(
			await standard_invoke<UploadedAssetsType>("get_uploaded_assets"),
		);
	};

	useEffect(() => {
		if (current) {
			const unlisten = getCurrentWebview().onDragDropEvent(
				async (event) => {
					if (event.payload.type === "drop" && !isUploading) {
						setIsUploading(true);
						document.body.style.cursor = "progress";
						await standard_invoke("upload_files_with_paths", {
							filesPath: event.payload.paths,
						});
						setIsUploading(false);
						document.body.style.cursor = "auto";
						loadUploadedAssets();
					}
				},
			);
			void loadUploadedAssets();

			return () => {
				unlisten.then((fn) => fn());
			};
		}
	}, [current]);

	return (
		<div className="flex flex-col gap-2 h-full">
			<Button
				disabled={isUploading}
				className="h-fit outline-dashed outline-1 hover:outline-muted-foreground"
				variant="ghost"
				onClick={async (event) => {
					event.preventDefault();
					event.stopPropagation();
					setIsUploading(true);
					document.body.style.cursor = "progress";
					await standard_invoke("upload_files_with_dialog");
					setIsUploading(false);
					document.body.style.cursor = "auto";
					await loadUploadedAssets();
				}}
				render={
					<div className="place-items-center p-4 gap-2 flex flex-col">
						<Upload />
						<h2
							className={
								isUploading
									? "text-muted-foreground shimmer"
									: ""
							}
						>
							{isUploading ? "Uploading..." : "Upload Files"}
						</h2>
						<p className="text-muted-foreground">
							Either images or video
						</p>
					</div>
				}
			/>

			<Card className="flex-1">
				{uploadedAssets &&
					Object.entries(uploadedAssets).map(
						([frameFile, framePaths]) => (
							<div>
								<span>{frameFile}</span>
							</div>
						),
					)}
			</Card>
		</div>
	);
}
export default UploadSidebar;
