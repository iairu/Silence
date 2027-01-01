// The twelve characters a player can choose. Nothing about hidden loyalties belongs in this file.
// Texts come from game-design/classes/classes.md. bond: where the character starts to lean, or "" for no bond yet.
export const characters = [
  { id: "fighter", name: "Fighter", bond: "", weapon: "Sword and shield", fight: "Stands in front and parries.", more: ["Can grow into", "Warden, Smith or Bellringer."] },
  { id: "helper", name: "Helper", bond: "", weapon: "Staff", fight: "Keeps others going with simple healing.", more: ["Can grow into", "Linkbearer, Mender or Storyteller."] },
  { id: "traveller", name: "Traveller", bond: "", weapon: "Bow and tools", fight: "Quick feet. Gets there and back.", more: ["Can grow into", "Reckoner, Hearthkeeper or Courier."] },
  { id: "warden", name: "Warden", bond: "Oath", weapon: "Greatsword", fight: "Parries blows meant for others.", more: ["In a town", "Swears protection, and is held to it."] },
  { id: "linkbearer", name: "Linkbearer", bond: "Oath", weapon: "Chain", fight: "Ties foes to a place or to each other.", more: ["In a town", "Joins two people’s promises into one."] },
  { id: "reckoner", name: "Reckoner", bond: "Oath", weapon: "Hammer", fight: "Hits harder for each promise kept.", more: ["In a town", "Settles disputes and remembers who owes what."] },
  { id: "smith", name: "Smith", bond: "Hearth", weapon: "Tongs and anvil", fight: "Repairs gear and gates mid-fight.", more: ["In a town", "Makes what a town lacks."] },
  { id: "mender", name: "Mender", bond: "Hearth", weapon: "Staff", fight: "Heals, and clears blur from the ground.", more: ["In a town", "Hears what people only say when they are ill."] },
  { id: "hearthkeeper", name: "Hearthkeeper", bond: "Hearth", weapon: "Iron pot and lid", fight: "Shields allies and feeds them before a hunt.", more: ["In a town", "Gets rivals to sit at one table."] },
  { id: "bellringer", name: "Bellringer", bond: "Song", weapon: "Great bell", fight: "Its sound cracks shells and wakes frozen allies.", more: ["In a town", "Calls a whole town together."] },
  { id: "storyteller", name: "Storyteller", bond: "Song", weapon: "Masks", fight: "Repeats a move from an earlier fight.", more: ["In a town", "Shapes a truth into a story people keep."] },
  { id: "courier", name: "Courier", bond: "Song", weapon: "Bow", fight: "Fastest of all, and hard to surround.", more: ["In a town", "Carries verses and news between towns."] },
];
