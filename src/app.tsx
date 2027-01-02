import { useState } from "react";

import { ThemeProvider } from "@/components/theme-provider";
import { Toaster } from "@/components/ui/toast";
import { SidebarProvider } from "@/components/ui/sidebar";

import BlocklyEditor from "@/app-gui/blockly-editor";
import LeftSidebar, { LeftSidebarTrigger } from "@/app-gui/left-sidebar";
import ProjectDialog from "@/app-gui/project-dialog";
import { standard_invoke } from "./lib/utils";
import PopupProvider from "./app-gui/popup-context";

function App() {
	const [onChooseProject, setOnChooseProject] = useState<boolean>(true);

	return (
		<ThemeProvider>
			<PopupProvider>
				<Toaster />
				<SidebarProvider className="h-screen w-screen">
					<LeftSidebar
					current={!onChooseProject} 
						onCloseProject={async () => {
							await standard_invoke("close_project");
							setOnChooseProject(true);
						}}
					/>
					<main className="h-screen w-screen">
						<LeftSidebarTrigger />
						<BlocklyEditor current={!onChooseProject} />
					</main>
				</SidebarProvider>

				<ProjectDialog
					open={onChooseProject}
					setOpen={setOnChooseProject}
				/>
			</PopupProvider>
		</ThemeProvider>
	);
}

export default App;
