// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.NSExistsCommand`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.NSExistsCommand",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct NsExistsCommand {
    pub(crate) absent: Absent,
}

impl Clone for NsExistsCommand {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsExistsCommand {
    /// The value as a `Foundation.NSScriptCommand`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_script_command(&self) -> NsScriptCommand {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSExistsCommand`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsExistsCommand> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsExistsCommand) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsExistsCommand {
    /// `Foundation.NSExistsCommand.init(commandDescription:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(commandDescription:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn with_command_description(
        platform: Platform,
        command_def: &NsScriptCommandDescription,
    ) -> NsExistsCommand {
        let _ = command_def;
        platform.never()
    }

    /// `Foundation.NSExistsCommand.init(coder:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(coder:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn with_coder(platform: Platform, in_coder: &NsCoder) -> Option<NsExistsCommand> {
        let _ = in_coder;
        platform.never()
    }

    /// `Foundation.NSExistsCommand.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> NsExistsCommand {
        platform.never()
    }
}

/// `Foundation.NSExpression`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSExpression"))]
pub struct NsExpression {
    pub(crate) absent: Absent,
}

impl Clone for NsExpression {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsExpression {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSExpression`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsExpression> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsExpression) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsExpression {
    /// `Foundation.NSExpression.init(format:argumentArray:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(format:argumentArray:)"))]
    pub fn with_format_argument_array(
        platform: Platform,
        expression_format: &str,
        arguments: &[&NsObject],
    ) -> NsExpression {
        let _ = (expression_format, arguments);
        platform.never()
    }

    /// `Foundation.NSExpression.init(forConstantValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(forConstantValue:)"))]
    pub fn with_for_constant_value(platform: Platform, obj: Option<&NsObject>) -> NsExpression {
        let _ = obj;
        platform.never()
    }

    /// `Foundation.NSExpression.expressionForEvaluatedObject()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "expressionForEvaluatedObject()")
    )]
    pub fn expression_for_evaluated_object(platform: Platform) -> NsExpression {
        platform.never()
    }

    /// `Foundation.NSExpression.init(forVariable:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(forVariable:)"))]
    pub fn with_for_variable(platform: Platform, string: &str) -> NsExpression {
        let _ = string;
        platform.never()
    }

    /// `Foundation.NSExpression.init(forKeyPath:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(forKeyPath:)"))]
    pub fn with_for_key_path(platform: Platform, key_path: &str) -> NsExpression {
        let _ = key_path;
        platform.never()
    }

    /// `Foundation.NSExpression.init(forFunction:arguments:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(forFunction:arguments:)"))]
    pub fn with_for_function_arguments(
        platform: Platform,
        name: &str,
        parameters: &[&NsObject],
    ) -> NsExpression {
        let _ = (name, parameters);
        platform.never()
    }

    /// `Foundation.NSExpression.init(forAggregate:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(forAggregate:)"))]
    pub fn with_for_aggregate(
        platform: Platform,
        subexpressions: &[&NsExpression],
    ) -> NsExpression {
        let _ = subexpressions;
        platform.never()
    }

    /// `Foundation.NSExpression.init(forUnionSet:with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(forUnionSet:with:)"))]
    pub fn with_for_union_set_with(
        platform: Platform,
        left: &NsExpression,
        right: &NsExpression,
    ) -> NsExpression {
        let _ = (left, right);
        platform.never()
    }

    /// `Foundation.NSExpression.init(forIntersectSet:with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(forIntersectSet:with:)"))]
    pub fn with_for_intersect_set_with(
        platform: Platform,
        left: &NsExpression,
        right: &NsExpression,
    ) -> NsExpression {
        let _ = (left, right);
        platform.never()
    }

    /// `Foundation.NSExpression.init(forMinusSet:with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(forMinusSet:with:)"))]
    pub fn with_for_minus_set_with(
        platform: Platform,
        left: &NsExpression,
        right: &NsExpression,
    ) -> NsExpression {
        let _ = (left, right);
        platform.never()
    }
}
