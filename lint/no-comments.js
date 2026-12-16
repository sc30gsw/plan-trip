const noComments = {
  meta: {
    type: 'suggestion',
    messages: {
      comment: 'Comments are not allowed. Say it in names and types, or in docs/spec.md and .ael/system.k.',
    },
    schema: [],
  },
  create(context) {
    return {
      Program() {
        for (const comment of context.sourceCode.getAllComments()) {
          context.report({ loc: comment.loc, messageId: 'comment' });
        }
      },
    };
  },
};

export default {
  meta: { name: 'plan-trip' },
  rules: { 'no-comments': noComments },
};
