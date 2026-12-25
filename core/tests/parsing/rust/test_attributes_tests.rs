// Copyright (c) 2026 Matjaz Domen Pecan
// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use dry4rust::parsing::rust::test_attributes::has_cfg_test_attr;
use dry4rust::parsing::rust::test_attributes::has_test_attr;
use syn::File;
use syn::Item;
use syn::ItemMod;
use syn::parse_str;

// `test` given to another attribute is no cfg(test).
#[test]
fn has_cfg_test_attr_of_test_given_to_another_attribute_is_false() {
    // Arrange
    let module: ItemMod = parse_str("#[serial(test)] mod checks {}").expect("parses");

    // Act & Assert
    assert!(!has_cfg_test_attr(&module.attrs));
}

#[test]
fn test_has_cfg_test_attr() {
    // Arrange & Act
    let file: File = parse_str(
        r"
        #[cfg(test)]
        mod tests {}
        mod normal {}
        ",
    )
    .unwrap();

    let items = &file.items;

    // Assert
    if let Item::Mod(m) = &items[0] {
        assert!(has_cfg_test_attr(&m.attrs));
    } else {
        panic!("expected module");
    }
    if let Item::Mod(m) = &items[1] {
        assert!(!has_cfg_test_attr(&m.attrs));
    } else {
        panic!("expected module");
    }
}

#[test]
fn test_has_test_attr() {
    // Arrange & Act
    let file: File = parse_str(
        r"
        #[test]
        fn my_test() {}
        fn normal() {}
        ",
    )
    .unwrap();

    let items = &file.items;

    // Assert
    if let Item::Fn(f) = &items[0] {
        assert!(has_test_attr(&f.attrs));
    } else {
        panic!("expected function");
    }
    if let Item::Fn(f) = &items[1] {
        assert!(!has_test_attr(&f.attrs));
    } else {
        panic!("expected function");
    }
}
