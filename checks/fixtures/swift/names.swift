// Fixture for callable names (checks/slop/tests.rs). Every callable here is CC 1.

struct Card {
	var body: String {
		"card"
	}

	@MainActor
	func footer() -> String {
		"footer"
	}

	init(x: Int) {
	}
}
