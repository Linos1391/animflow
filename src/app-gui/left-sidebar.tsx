import { cn } from "cn";
import { ChevronsLeft, Moon, Sun, SunMoon, Settings } from "lucide-react";

import { Theme, useTheme } from "@/components/theme-provider";
import { Button } from "@/components/ui/button";
import { Separator } from "@/components/ui/separator";
import {
	Sidebar,
	SidebarContent,
	SidebarFooter,
	SidebarMenu,
	SidebarMenuButton,
	useSidebar,
} from "@/components/ui/sidebar";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";

import UploadSidebar from "@/app-gui/upload-sidebar";
import SettingSidebar from "@/app-gui/setting-sidebar";

export function LeftSidebarTrigger({
	className,
	onClick,
	...props
}: React.ComponentProps<typeof Button>) {
	const { state, toggleSidebar } = useSidebar();

	return (
		<Button
			data-sidebar="trigger"
			data-slot="sidebar-trigger"
			variant="outline"
			size="icon-lg"
			className={cn("z-10 absolute rounded-l-none", className)}
			onClick={(event) => {
				onClick?.(event);
				toggleSidebar();
			}}
			{...props}
		>
			{state == "expanded" ? <ChevronsLeft /> : <Settings />}
			<span className="sr-only">Toggle Upload Sidebar</span>
		</Button>
	);
}

type LeftSidebarProps = {
	current: boolean,
	onCloseProject: () => void;
};

function LeftSidebar({ current, onCloseProject }: LeftSidebarProps) {
	const { theme, setTheme } = useTheme();
	// Light -> Dark -> System
	function future_theme(): Theme {
		return theme === "light"
			? "dark"
			: theme === "dark"
				? "system"
				: "light";
	}

	return (
		<Sidebar side="left" className="flex">
			<SidebarContent>
				<Tabs defaultValue="upload" className="w-full h-full p-2">
					<TabsContent value="upload">
						<UploadSidebar current={current} />
					</TabsContent>
					<TabsContent value="setting">
						<SettingSidebar />
					</TabsContent>

					<TabsList className="w-full">
						<TabsTrigger value="upload">Upload</TabsTrigger>
						<TabsTrigger value="setting">Setting</TabsTrigger>
					</TabsList>
				</Tabs>
			</SidebarContent>

			<Separator />

			<SidebarFooter>
				<SidebarMenu className="flex flex-row gap-2">
					<SidebarMenuButton
						className="w-fit grow"
						onClick={onCloseProject}
						render={<Button variant="outline" />}
					>
						Close Project
					</SidebarMenuButton>
					<SidebarMenuButton
						className="w-fit"
						onClick={() => {
							setTheme(future_theme());
						}}
						aria-label={`Change theme to `}
						render={<Button />}
					>
						{theme === "light" ? (
							<Sun />
						) : theme === "dark" ? (
							<Moon />
						) : (
							<SunMoon />
						)}
					</SidebarMenuButton>
				</SidebarMenu>
			</SidebarFooter>
		</Sidebar>
	);
}
export default LeftSidebar;
