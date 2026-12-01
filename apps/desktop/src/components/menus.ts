import { Menu, MenuItem, PredefinedMenuItem, Submenu } from "@tauri-apps/api/menu";
import { api, store, type UiTab } from "../api";

type Zone = "favorites" | "pinned" | "today";

/** Native context menu for a tab row. */
export async function tabMenu(tab: UiTab, zone: Zone, startRename: () => void) {
  const spaces = store.state.spaces.filter((s) => s.id !== store.state.active_space);
  const items = [
    await MenuItem.new({ text: "Rename…", action: startRename }),
    await PredefinedMenuItem.new({ item: "Separator" }),
    zone === "today"
      ? await MenuItem.new({ text: "Pin Tab", action: () => api.moveTab(tab.id, { zone: "pinned", folder: null }) })
      : await MenuItem.new({ text: "Move to Today", action: () => api.moveTab(tab.id, { zone: "today" }) }),
    zone !== "favorites"
      ? await MenuItem.new({ text: "Add to Favorites", action: () => api.moveTab(tab.id, { zone: "favorites" }) })
      : await MenuItem.new({ text: "Pin Instead", action: () => api.moveTab(tab.id, { zone: "pinned", folder: null }) }),
    await MenuItem.new({
      text: "Split with Current Tab",
      enabled: store.state.active_tab !== tab.id,
      action: () => api.splitWith(tab.id),
    }),
    ...(spaces.length
      ? [
          await Submenu.new({
            text: "Move to Space",
            items: await Promise.all(
              spaces.map((s) => MenuItem.new({ text: s.name, action: () => api.moveToSpace(tab.id, s.id) })),
            ),
          }),
        ]
      : []),
    await MenuItem.new({ text: "Copy Link", action: () => navigator.clipboard.writeText(tab.url) }),
    await PredefinedMenuItem.new({ item: "Separator" }),
    ...(tab.home_url && tab.home_url !== tab.url
      ? [await MenuItem.new({ text: "Back to Pinned Page", action: () => api.reset(tab.id) })]
      : []),
    await MenuItem.new({ text: zone === "today" ? "Close Tab" : "Unload Tab", action: () => api.close(tab.id) }),
  ];
  const menu = await Menu.new({ items });
  await menu.popup();
}

export async function folderMenu(id: number, startRename: () => void) {
  const menu = await Menu.new({
    items: [
      await MenuItem.new({ text: "Rename…", action: startRename }),
      await MenuItem.new({ text: "New Folder Inside", action: () => api.createFolder(id, "New Folder") }),
      await PredefinedMenuItem.new({ item: "Separator" }),
      await MenuItem.new({ text: "Delete Folder (keep tabs)", action: () => api.deleteFolder(id) }),
    ],
  });
  await menu.popup();
}

export async function spaceMenu(id: number, rename: () => void) {
  const canDelete = store.state.spaces.length > 1;
  const accents = ["#E8B04B", "#6FA8DC", "#8BC48A", "#D58AC0", "#E07A5F", "#7C83DB", "#9A9389"];
  const menu = await Menu.new({
    items: [
      await MenuItem.new({ text: "Rename Space…", action: rename }),
      await Submenu.new({
        text: "Color",
        items: await Promise.all(
          ["Amber", "Sky", "Sage", "Orchid", "Coral", "Iris", "Stone"].map((name, i) =>
            MenuItem.new({ text: name, action: () => api.updateSpace(id, { accent: accents[i] }) }),
          ),
        ),
      }),
      await PredefinedMenuItem.new({ item: "Separator" }),
      await MenuItem.new({ text: "Delete Space", enabled: canDelete, action: () => api.removeSpace(id) }),
    ],
  });
  await menu.popup();
}
